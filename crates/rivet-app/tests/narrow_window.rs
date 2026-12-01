use futures::channel::mpsc::unbounded;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AnyWindowHandle, AppContext as _, TestAppContext, WindowOptions, point, px, size};
use rivet_app::Shell;
use rivet_core::browse::Index;
use rivet_core::install::{DEFAULT_PROFILE, Installed};
use rivet_core::settings::{GameSettings, Settings};
use rivet_core::{Command, Msg, State};
use thunderstore_engine::ecosystem::Ecosystem;
use thunderstore_engine::models::{Package, PackageIndex};

/// Window widths through each stage: names on the toolbar's buttons, only
/// icons, the toolbar on two rows, the detail pane closed, and the sidebar
/// a strip.
const WIDTHS: [f32; 6] = [1400., 1150., 1000., 850., 640., 480.];

/// The controls each view adds to the toolbar.
const VIEWS: [(&str, &[&str]); 2] = [
  (
    "tab-installed",
    &["installed-search", "installed-sort", "install-zip"],
  ),
  ("tab-browse", &["package-search", "browse-sort", "refresh"]),
];

/// The controls the full sidebar always shows.
const SIDEBAR: [&str; 4] = [
  "switch-game",
  "launch-modded",
  "launch-vanilla",
  "new-profile",
];
/// The controls the strip the sidebar collapses to always shows.
const STRIP: [&str; 5] = [
  "expand-sidebar",
  "strip-launch-modded",
  "strip-launch-vanilla",
  "strip-switch-game",
  "strip-settings",
];

#[gpui_kit::test]
fn the_sidebar_opened_over_the_list_stays_closed_after_leaving_the_game(cx: &mut TestAppContext) {
  let window = open_valheim(cx);

  cx.simulate_window_resize(window, size(px(480.), px(800.)));
  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);
    window.click("expand-sidebar", cx);
    window.render_frame(cx);
    window.within("sidebar").click("open-settings", cx);
    window.render_frame(cx);
    window.click("close-settings", cx);
    window.render_frame(cx);

    assert!(window.try_find("sidebar-strip").is_some());
    assert!(
      window.try_find("sidebar").is_none(),
      "the sidebar opened over the list again"
    );
  })
  .unwrap();
}

#[gpui_kit::test]
fn every_control_stays_inside_the_window_at_every_width(cx: &mut TestAppContext) {
  let window = open_valheim(cx);
  let widths = WIDTHS.iter().map(|width| (*width, false));
  let closed = WIDTHS.iter().map(|width| (*width, true));

  for (width, closed) in widths.chain(closed) {
    cx.simulate_window_resize(window, size(px(width), px(800.)));
    cx.update_window(window, |_, window, cx| {
      window.render_frame(cx);

      if closed && window.try_find("close-details").is_some() {
        window.click("close-details", cx);
      }

      let mut list = None;

      for (tab, tools) in VIEWS {
        window.click(tab, cx);
        window.render_frame(cx);

        let top = window.find("mod-list").bounds().top();

        assert_eq!(
          *list.get_or_insert(top),
          top,
          "switching views moved the list in a {width}px window"
        );

        let sidebar = if window.try_find("sidebar").is_some() {
          &SIDEBAR[..]
        } else {
          &STRIP[..]
        };
        let shared = ["tab-installed", "tab-browse", "filter-menu", "mod-list"];
        let details = window.try_find("open-details").map(|_| "open-details");

        for id in shared.iter().chain(tools).chain(sidebar).chain(&details) {
          let bounds = window.find(*id).bounds();

          assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(width),
            "{id} on {tab} is outside a {width}px window: {bounds:?}"
          );
        }
      }
    })
    .unwrap();
  }
}

#[gpui_kit::test]
fn the_pane_hides_where_it_does_not_fit_and_comes_back_at_its_dragged_width(
  cx: &mut TestAppContext,
) {
  let window = open_valheim(cx);

  cx.simulate_window_resize(window, size(px(1400.), px(800.)));

  let dragged = cx
    .update_window(window, |_, window, cx| {
      window.render_frame(cx);

      let pane = window.find("details").bounds();
      let from = point(pane.left() - px(2.), pane.center().y);

      window.drag(from, point(from.x - px(100.), from.y), cx);
      window.render_frame(cx);
      window.find("details").bounds().size.width
    })
    .unwrap();

  cx.simulate_window_resize(window, size(px(850.), px(800.)));
  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);

    assert!(
      window.try_find("details").is_none(),
      "the pane did not hide"
    );
    assert!(
      window.try_find("open-details").is_none(),
      "Details offers a pane that does not fit"
    );
  })
  .unwrap();
  cx.simulate_window_resize(window, size(px(1400.), px(800.)));
  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);

    let width = window.find("details").bounds().size.width;

    assert!(
      (width - dragged).abs() < px(1.),
      "the pane came back {width:?} wide, not {dragged:?}"
    );
  })
  .unwrap();
}

#[gpui_kit::test]
fn a_pane_the_user_closed_stays_closed_through_a_narrow_window(cx: &mut TestAppContext) {
  let window = open_valheim(cx);

  cx.simulate_window_resize(window, size(px(1400.), px(800.)));
  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);
    window.click("close-details", cx);
  })
  .unwrap();

  for width in [850., 1400.] {
    cx.simulate_window_resize(window, size(px(width), px(800.)));
    cx.update_window(window, |_, window, cx| {
      window.render_frame(cx);

      assert!(
        window.try_find("details").is_none(),
        "the pane opened at {width}px"
      );
    })
    .unwrap();
  }

  cx.update_window(window, |_, window, _| {
    assert!(window.try_find("open-details").is_some());
  })
  .unwrap();
}

#[gpui_kit::test]
fn the_collapsed_sidebar_opens_over_the_list_with_the_profiles_and_launch_buttons(
  cx: &mut TestAppContext,
) {
  let window = open_valheim(cx);

  cx.simulate_window_resize(window, size(px(480.), px(800.)));
  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);

    assert!(window.try_find("sidebar").is_none(), "the sidebar is full");

    let list = window.find("mod-list").bounds();

    window.click("expand-sidebar", cx);
    window.render_frame(cx);

    for id in [
      "launch-modded",
      "launch-vanilla",
      "pick-profile-Default",
      "new-profile",
      "import-profile",
      "close-sidebar",
    ] {
      let bounds = window.within("sidebar").find(id).bounds();

      assert!(
        bounds.left() >= px(0.) && bounds.right() <= px(480.),
        "{id} is outside the window: {bounds:?}"
      );
    }

    assert_eq!(window.find("mod-list").bounds(), list, "the list moved");

    window.click("close-sidebar", cx);
    window.render_frame(cx);

    assert!(window.try_find("sidebar").is_none(), "Hide sidebar kept it");

    window.click("expand-sidebar", cx);
    window.render_frame(cx);
    window.click_at("sidebar-backdrop", point(px(400.), px(400.)), cx);
    window.render_frame(cx);

    assert!(
      window.try_find("sidebar").is_none(),
      "a click beside the sidebar kept it"
    );
  })
  .unwrap();
}

#[gpui_kit::test]
fn widening_the_window_again_restores_the_full_layout(cx: &mut TestAppContext) {
  let window = open_valheim(cx);

  for width in [480., 1400.] {
    cx.simulate_window_resize(window, size(px(width), px(800.)));
    cx.update_window(window, |_, window, cx| window.render_frame(cx))
      .unwrap();
  }

  cx.update_window(window, |_, window, _| {
    assert_eq!(window.find("sidebar").bounds().size.width, px(248.));
    assert!(window.try_find("sidebar-strip").is_none());
    assert_eq!(
      window.find("toolbar").bounds().size.height,
      px(36.),
      "the toolbar kept two rows"
    );
    assert!(
      window.try_find("details").is_some(),
      "the pane stayed hidden"
    );
  })
  .unwrap();
}

/// Opens Valheim on its Default profile, empty, with the package list
/// loaded.
fn open_valheim(cx: &mut TestAppContext) -> AnyWindowHandle {
  cx.update(gpui_kit::init);

  let (commands, _sent) = unbounded::<Command>();
  let (answers, inbox) = unbounded::<Msg>();
  let (window, _) = cx.update(|cx| {
    gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
      cx.new(|cx| Shell::new(State::new(valheim()), commands, inbox, window, cx))
    })
    .expect("open test window")
  });
  let settings = Settings {
    last_game: Some("valheim".to_string()),
    games: [(
      "valheim".to_string(),
      GameSettings::new("/games/valheim".to_string()),
    )]
    .into(),
    ..Settings::default()
  };

  for msg in [
    Msg::SettingsLoaded(Ok(settings)),
    Msg::CachedIndexRead {
      community: "valheim".to_string(),
      index: Ok(Some(index())),
    },
    Msg::ProfileOpened {
      game: "valheim".to_string(),
      profile: DEFAULT_PROFILE.to_string(),
      installed: Ok(Installed::new()),
    },
  ] {
    answers.unbounded_send(msg).unwrap();
  }

  cx.run_until_parked();

  window
}

/// `Owner-ModA`, in Tools.
fn index() -> Index {
  let packages = serde_json::json!([{
    "name": "ModA",
    "full_name": "Owner-ModA",
    "owner": "Owner",
    "package_url": "https://example.com/ModA",
    "date_created": "2024-01-01T12:00:00Z",
    "date_updated": "2024-03-01T12:00:00Z",
    "uuid4": "pkg-ModA",
    "rating_score": 1,
    "is_pinned": false,
    "is_deprecated": false,
    "has_nsfw_content": false,
    "categories": ["Tools"],
    "versions": [{
      "name": "ModA",
      "full_name": "Owner-ModA",
      "description": "A mod",
      "icon": "icon.png",
      "version_number": "1.0.0",
      "dependencies": [],
      "download_url": "http://mock/dl/ModA-1.0.0.zip",
      "downloads": 5,
      "date_created": "2024-01-01T12:00:00Z",
      "website_url": "",
      "is_active": true,
      "uuid4": "ver-ModA-1.0.0",
      "file_size": 1024,
    }],
  }]);
  let packages: Vec<Package> = serde_json::from_value(packages).unwrap();

  PackageIndex::from(packages).into()
}

/// Valheim, whose mods Rivet installs.
fn valheim() -> Ecosystem {
  Ecosystem::from_json(
    r#"{
      "games": {
        "valheim": {
          "label": "valheim",
          "meta": { "displayName": "Valheim" },
          "r2modman": [{
            "gameInstanceType": "game",
            "exeNames": ["valheim.x86_64"],
            "packageIndex": "https://thunderstore.io/c/valheim/api/v1/package/",
            "installRules": [{ "route": "BepInEx/plugins", "isDefaultLocation": true }]
          }]
        }
      },
      "modloaderPackages": []
    }"#,
  )
  .unwrap()
}

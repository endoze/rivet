//! The credits page, opened from the settings.

use futures::channel::mpsc::unbounded;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
  AnyWindowHandle, AppContext as _, ScrollDelta, TestAppContext, WindowOptions, point, px,
};
use rivet_app::Shell;
use rivet_core::settings::{GameSettings, Settings};
use rivet_core::{Command, Msg, State};
use thunderstore_engine::ecosystem::Ecosystem;

fn one_game() -> Ecosystem {
  Ecosystem::from_json(
    r#"{
      "games": {
        "valheim": {
          "label": "valheim",
          "meta": { "displayName": "Valheim" },
          "r2modman": [{
            "gameInstanceType": "game",
            "exeNames": ["valheim.x86_64"],
            "packageIndex": "https://thunderstore.io/c/valheim/api/v1/package/"
          }]
        }
      }
    }"#,
  )
  .unwrap()
}

/// Clicks the element `id`, then lets every message it caused land.
fn click(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) {
  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);
    window.click(id, cx);
    window.render_frame(cx);
  })
  .unwrap();
  cx.run_until_parked();
}

fn shows(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) -> bool {
  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);

    window.try_find(id).is_some()
  })
  .unwrap()
}

#[gpui_kit::test]
fn credits_open_from_settings_show_a_license_on_request_and_return(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);

  let (commands, _sent) = unbounded::<Command>();
  let (answers, inbox) = unbounded::<Msg>();
  let (window, _) = cx.update(|cx| {
    gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
      cx.new(|cx| Shell::new(State::new(one_game()), commands, inbox, window, cx))
    })
    .expect("open test window")
  });
  let settings = Settings {
    last_game: Some("valheim".to_string()),
    games: [("valheim".to_string(), GameSettings::new("/games/Valheim"))].into(),
    ..Settings::default()
  };

  answers
    .unbounded_send(Msg::SettingsLoaded(Ok(settings)))
    .unwrap();
  cx.run_until_parked();
  click(cx, window, "open-settings");
  cx.update_window(window, |_, window, cx| {
    window.scroll(
      "settings-page",
      ScrollDelta::Pixels(point(px(0.), px(-2000.))),
      cx,
    );
  })
  .unwrap();
  click(cx, window, "open-credits");

  assert!(
    shows(cx, window, "credits-page"),
    "the credits did not open"
  );
  assert!(
    !shows(cx, window, "bundled-license-1"),
    "a license showed before it was asked for"
  );

  click(cx, window, "toggle-bundled-license-1");

  assert!(
    shows(cx, window, "bundled-license-1"),
    "Show license showed nothing"
  );

  cx.update_window(window, |_, window, cx| {
    window.scroll(
      "credits-page",
      ScrollDelta::Pixels(point(px(0.), px(-2000.))),
      cx,
    );
  })
  .unwrap();
  click(cx, window, "open-licenses");

  assert!(
    shows(cx, window, "licenses-page"),
    "View licenses did not open the licenses"
  );

  click(cx, window, "license-row-0-license");

  assert!(
    shows(cx, window, "license-details"),
    "choosing a crate showed no license"
  );

  click(cx, window, "close-license");

  assert!(
    !shows(cx, window, "license-details"),
    "the license stayed open"
  );

  click(cx, window, "close-licenses");
  click(cx, window, "close-credits");

  assert!(
    shows(cx, window, "settings-page"),
    "Back did not return to the settings"
  );
}

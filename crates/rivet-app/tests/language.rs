//! The interface's language. Alone in its own test binary, since the
//! language is global to the process and would change other tests' text.

use futures::channel::mpsc::unbounded;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext, WindowOptions};
use rivet_app::{Shell, localize, text};
use rivet_core::settings::{GameSettings, Language, Settings};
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

#[gpui_kit::test]
fn choosing_spanish_in_settings_saves_it_and_shows_the_interface_in_spanish(
  cx: &mut TestAppContext,
) {
  cx.update(gpui_kit::init);

  let (commands, mut sent) = unbounded::<Command>();
  let (answers, inbox) = unbounded::<Msg>();
  let (window, _) = cx.update(|cx| {
    gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
      cx.new(|cx| Shell::new(State::new(one_game()), commands, inbox, window, cx))
    })
    .expect("open test window")
  });
  let settings = Settings {
    language: Language::English,
    last_game: Some("valheim".to_string()),
    games: [("valheim".to_string(), GameSettings::new("/games/Valheim"))].into(),
    ..Settings::default()
  };

  answers
    .unbounded_send(Msg::SettingsLoaded(Ok(settings)))
    .unwrap();
  cx.run_until_parked();

  let back = |cx: &mut TestAppContext| {
    cx.update_window(window, |_, window, cx| {
      window.render_frame(cx);
      window.find("close-settings").label().map(str::to_string)
    })
    .unwrap()
  };

  cx.update_window(window, |_, window, cx| {
    window.render_frame(cx);
    window.click("open-settings", cx);
    window.render_frame(cx);
  })
  .unwrap();

  assert_eq!(back(cx).as_deref(), Some("Back"));

  cx.update_window(window, |_, window, cx| {
    window.click("language", cx);
    window.render_frame(cx);
    window.click("language-es-ES", cx);
    window.render_frame(cx);
  })
  .unwrap();
  cx.run_until_parked();

  assert!(
    std::iter::from_fn(|| sent.try_recv().ok()).any(
      |command| matches!(command, Command::SaveSettings(saved) if saved.language == Language::Spanish)
    ),
    "choosing Spanish was not saved"
  );
  assert_eq!(back(cx).as_deref(), Some("Atrás"));
  assert_eq!(text::mod_count(1), "1 mod");
  assert_eq!(text::ago(0, 2 * 86_400), "hace 2 días");
  assert_eq!(text::filter_menu(0), "Filtrar");
  assert_eq!(text::filter_menu(3), "Filtrar (3)");

  localize::apply(Language::German);

  assert_eq!(text::mod_count(1), "1 Mod");
  assert_eq!(text::mod_count(2), "2 Mods");
  assert_eq!(text::ago(0, 2 * 86_400), "vor 2 Tagen");
  assert_eq!(text::filter_menu(3), "Filter (3)");
  assert_eq!(text::language_choice(Language::German), "Deutsch");

  for language in Language::ALL {
    if let Some(tag) = language.tag() {
      localize::apply(language);

      assert_eq!(localize::current(), tag, "{language:?} did not load");
    }
  }

  localize::apply(Language::English);

  assert_eq!(text::ago(0, 2 * 86_400), "2 days ago");
}

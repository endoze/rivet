//! The languages Rivet's interface text comes in, read from the Fluent files
//! under `i18n/`, and the one it shows now. English is the fallback, and the
//! build fails when another language lacks a message English has.

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::unic_langid::LanguageIdentifier;
use i18n_embed::{DesktopLanguageRequester, LanguageLoader as _};
use rivet_core::settings::Language;
use rust_embed::RustEmbed;
use std::sync::{LazyLock, Mutex, PoisonError};

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

/// The loader every message is looked up in, starting in English.
pub static LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
  let loader = fluent_language_loader!();

  loader
    .load_fallback_language(&Localizations)
    .expect("the English text loads");
  // Fluent wraps each placeable in Unicode isolation marks by default, which
  // only matter for right-to-left text and show up in copied strings.
  loader.set_use_isolating(false);

  loader
});

/// Looks a message up in [`LOADER`], checking at compile time that English
/// has it and that its arguments match.
macro_rules! fl {
  ($id:literal) => {
    i18n_embed_fl::fl!($crate::localize::LOADER, $id)
  };
  ($id:literal, $($args:tt)*) => {
    i18n_embed_fl::fl!($crate::localize::LOADER, $id, $($args)*)
  };
}

pub(crate) use fl;

/// The language last passed to [`apply`], so it loads only on a change.
static APPLIED: Mutex<Option<Language>> = Mutex::new(None);

/// Shows the interface in `language`, or for [`Language::System`] in the
/// first of the system's languages Rivet has, else English. Does nothing
/// when that is already the language chosen, so it can run on every render.
pub fn apply(language: Language) {
  let mut applied = APPLIED.lock().unwrap_or_else(PoisonError::into_inner);

  if *applied == Some(language) {
    return;
  }

  select(language);
  *applied = Some(language);
}

/// Loads `language` into [`LOADER`] and gpui-component's own text.
pub fn select(language: Language) {
  let requested = match language.tag() {
    None => DesktopLanguageRequester::requested_languages()
      .into_iter()
      .map(latin_american)
      .collect(),
    Some(tag) => vec![identifier(tag)],
  };

  i18n_embed::select(&*LOADER, &Localizations, &requested).ok();
  // Loading a language builds new bundles, which isolate placeables again.
  LOADER.set_use_isolating(false);
  gpui_kit::component::set_locale(&current());
}

/// The language Rivet shows now, such as `es-ES` or `pt-BR`.
pub fn current() -> String {
  LOADER.current_language().to_string()
}

/// Spanish from anywhere but Spain, such as `es-AR`, as `es-419`, since
/// language matching alone would give it Spain's Spanish.
fn latin_american(requested: LanguageIdentifier) -> LanguageIdentifier {
  let outside_spain = requested.language.as_str() == "es"
    && requested
      .region
      .is_some_and(|region| region.as_str() != "ES");

  if outside_spain {
    return identifier("es-419");
  }

  requested
}

fn identifier(tag: &str) -> LanguageIdentifier {
  tag.parse().expect("a valid language tag")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spanish_from_outside_spain_asks_for_latin_american_spanish() {
    assert_eq!(latin_american(identifier("es-AR")), identifier("es-419"));
    assert_eq!(latin_american(identifier("es-MX")), identifier("es-419"));
    assert_eq!(latin_american(identifier("es-US")), identifier("es-419"));
    assert_eq!(latin_american(identifier("es-419")), identifier("es-419"));
  }

  #[test]
  fn spain_unmarked_spanish_and_other_languages_are_left_alone() {
    assert_eq!(latin_american(identifier("es-ES")), identifier("es-ES"));
    assert_eq!(latin_american(identifier("es")), identifier("es"));
    assert_eq!(latin_american(identifier("pt-BR")), identifier("pt-BR"));
  }
}

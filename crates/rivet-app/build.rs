//! Fails the build when a language's Fluent file under `i18n/` lacks a
//! message English has, has one English lacks, or gives a message other
//! placeholders, so no text ships untranslated. Also embeds Rivet's icon in
//! Windows builds, where Explorer, the taskbar, and the window's title bar
//! all read it from the executable.

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The language every other must match.
const FALLBACK: &str = "en-US";
/// Each language's file under `i18n/<language>/`.
const DOMAIN: &str = "rivet-app.ftl";

fn main() {
  let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());

  println!("cargo:rerun-if-changed=build.rs");
  check_translations(&manifest.join("i18n"));
  embed_icon(&manifest);
}

/// Each message of a file, by id, with the placeholders it uses.
type Messages = BTreeMap<String, BTreeSet<String>>;

fn check_translations(root: &Path) {
  println!("cargo:rerun-if-changed={}", root.display());

  let english = messages(&root.join(FALLBACK).join(DOMAIN));
  let mut problems = Vec::new();

  for language in languages(root) {
    let file = root.join(&language).join(DOMAIN);

    println!("cargo:rerun-if-changed={}", file.display());

    let translated = messages(&file);

    for (id, placeholders) in &english {
      match translated.get(id) {
        None => problems.push(format!("{language} lacks `{id}`")),
        Some(theirs) if theirs != placeholders => problems.push(format!(
          "{language} `{id}` uses {theirs:?}, but {FALLBACK} uses {placeholders:?}"
        )),
        Some(_) => {}
      }
    }

    for id in translated.keys().filter(|id| !english.contains_key(*id)) {
      problems.push(format!("{language} has `{id}`, which {FALLBACK} lacks"));
    }
  }

  if !problems.is_empty() {
    panic!("translations are out of step:\n  {}", problems.join("\n  "));
  }
}

/// Every language folder under `root` but the fallback's.
fn languages(root: &Path) -> Vec<String> {
  let mut languages: Vec<String> = std::fs::read_dir(root)
    .unwrap_or_else(|error| panic!("reading {}: {error}", root.display()))
    .filter_map(|entry| entry.ok())
    .filter(|entry| entry.path().is_dir())
    .filter_map(|entry| entry.file_name().into_string().ok())
    .filter(|language| language != FALLBACK)
    .collect();

  languages.sort();
  languages
}

fn messages(file: &Path) -> Messages {
  println!("cargo:rerun-if-changed={}", file.display());

  let source = std::fs::read_to_string(file)
    .unwrap_or_else(|error| panic!("reading {}: {error}", file.display()));
  let resource = fluent_syntax::parser::parse(source.as_str())
    .unwrap_or_else(|(_, errors)| panic!("{} does not parse: {errors:?}", file.display()));

  let mut messages = Messages::new();

  for entry in &resource.body {
    let Entry::Message(message) = entry else {
      continue;
    };
    let mut placeholders = BTreeSet::new();

    message
      .value
      .iter()
      .chain(message.attributes.iter().map(|attribute| &attribute.value))
      .for_each(|pattern| in_pattern(pattern, &mut placeholders));

    let id = message.id.name.to_string();

    if messages.insert(id.clone(), placeholders).is_some() {
      panic!("{} has `{id}` twice", file.display());
    }
  }

  messages
}

fn in_pattern(pattern: &Pattern<&str>, found: &mut BTreeSet<String>) {
  for element in &pattern.elements {
    if let PatternElement::Placeable { expression } = element {
      in_expression(expression, found);
    }
  }
}

fn in_expression(expression: &Expression<&str>, found: &mut BTreeSet<String>) {
  match expression {
    Expression::Select { selector, variants } => {
      in_inline(selector, found);

      for variant in variants {
        in_pattern(&variant.value, found);
      }
    }
    Expression::Inline(inline) => in_inline(inline, found),
  }
}

fn in_inline(inline: &InlineExpression<&str>, found: &mut BTreeSet<String>) {
  match inline {
    InlineExpression::VariableReference { id } => {
      found.insert(id.name.to_string());
    }
    InlineExpression::FunctionReference { arguments, .. } => {
      for argument in &arguments.positional {
        in_inline(argument, found);
      }

      for argument in &arguments.named {
        in_inline(&argument.value, found);
      }
    }
    InlineExpression::Placeable { expression } => in_expression(expression, found),
    _ => {}
  }
}

fn embed_icon(manifest: &Path) {
  let icon = manifest.join("assets/icon/rivet.ico");

  println!("cargo:rerun-if-changed={}", icon.display());

  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
    return;
  }

  let script = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("rivet.rc");
  let icon = icon.to_string_lossy().replace('\\', "/");

  // gpui loads the window's icon as resource 1.
  std::fs::write(&script, format!("1 ICON \"{icon}\"\n")).expect("writing rivet.rc");

  embed_resource::compile(&script, embed_resource::NONE)
    .manifest_optional()
    .unwrap();
}

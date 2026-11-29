//! The credits page, with who made Rivet and the fonts and icons it bundles,
//! and the licenses page, listing every crate Rivet is built from with its
//! license, as `credits/licenses.json` records them. `credits/generate.sh`
//! rewrites that file from the dependency tree.

use crate::palette::Palette;
use crate::theme::{Typography as _, spec};
use crate::{
  DETAILS_MIN_WIDTH, DETAILS_SHARE, LIST_MIN_WIDTH, MAIN_PADDING, PANE_RADIUS, SEARCH_WIDTH,
  SETTINGS_MAX_WIDTH, Shell, setting_hint, setting_row, settings_section, text,
};
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, IconName, Sizable as _, Theme, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
  AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
  Pixels, SharedString, Styled as _, TestSupportExt as _, Window, div, uniform_list,
};
use rivet_core::Msg;
use serde::Deserialize;
use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

/// Rivet's author, by their GitHub name.
pub const AUTHOR: &str = "endoze";
/// The author's GitHub profile.
pub const PROFILE: &str = "https://github.com/endoze";
/// Rivet's source repository.
pub const REPOSITORY: &str = "https://github.com/endoze/rivet";
/// Where problems with Rivet are reported.
pub const ISSUES: &str = "https://github.com/endoze/rivet/issues";

/// A row of the licenses page's list, in pixels.
const LICENSE_ROW_HEIGHT: f32 = 56.0;

/// One license text and the crates Rivet uses under it. Crates under the same
/// license with different copyright lines each have their own text.
#[derive(Debug, Deserialize)]
pub struct License {
  /// The license's SPDX identifier, such as `MIT`.
  pub id: String,
  /// The license's full name, such as `MIT License`.
  pub name: String,
  /// The license text, with the copyright lines of the crates using it.
  pub text: String,
  /// The crates Rivet uses under this text.
  pub crates: Vec<Crate>,
}

/// A crate Rivet is built from.
#[derive(Debug, Deserialize)]
pub struct Crate {
  pub name: String,
  pub version: String,
  /// The crate's source repository, when its manifest names one.
  pub repository: Option<String>,
}

impl Crate {
  /// The crate as `name version`, which names it on the licenses page.
  pub fn key(&self) -> String {
    format!("{} {}", self.name, self.version)
  }

  /// Where the crate's source is: its repository, else its crates.io page.
  ///
  /// ```
  /// use rivet_app::credits::Crate;
  ///
  /// let unlinked = Crate {
  ///   name: "colored".to_string(),
  ///   version: "3.1.1".to_string(),
  ///   repository: None,
  /// };
  ///
  /// assert_eq!(unlinked.source(), "https://crates.io/crates/colored/3.1.1");
  /// ```
  pub fn source(&self) -> String {
    match &self.repository {
      Some(repository) => repository.clone(),
      None => format!("https://crates.io/crates/{}/{}", self.name, self.version),
    }
  }
}

/// Every crate license, as `credits/licenses.json` records them.
pub fn licenses() -> &'static [License] {
  static LICENSES: LazyLock<Vec<License>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../credits/licenses.json"))
      .expect("credits/licenses.json parses")
  });

  &LICENSES
}

/// Every crate with the license Rivet uses it under, by name. A crate under
/// two licenses at once is listed under each.
pub fn crates() -> &'static [(&'static Crate, &'static License)] {
  static CRATES: LazyLock<Vec<(&'static Crate, &'static License)>> = LazyLock::new(|| {
    let mut crates: Vec<_> = licenses()
      .iter()
      .flat_map(|license| license.crates.iter().map(move |krate| (krate, license)))
      .collect();

    crates.sort_by_cached_key(|(krate, license)| {
      (
        krate.name.to_lowercase(),
        krate.version.clone(),
        license.id.clone(),
      )
    });

    crates
  });

  &CRATES
}

/// How many crates Rivet is built from, each counted once however many
/// licenses it is under.
pub fn crate_count() -> usize {
  crates()
    .iter()
    .map(|(krate, _)| krate.key())
    .collect::<HashSet<_>>()
    .len()
}

/// The crates whose name holds `query`, ignoring case, as indexes into
/// [`crates`].
///
/// ```
/// use rivet_app::credits::{crates, matching};
///
/// let found = matching("SERDE_JSON");
///
/// assert!(!found.is_empty());
/// assert!(found.iter().all(|&index| crates()[index].0.name.contains("serde_json")));
/// ```
pub fn matching(query: &str) -> Vec<usize> {
  let query = query.trim().to_lowercase();

  crates()
    .iter()
    .enumerate()
    .filter(|(_, (krate, _))| krate.name.to_lowercase().contains(&query))
    .map(|(index, _)| index)
    .collect()
}

/// The crate named `key`, as `name version`, with its license.
pub fn find(key: &str) -> Option<(&'static Crate, &'static License)> {
  crates()
    .iter()
    .find(|(krate, _)| krate.key() == key)
    .copied()
}

/// A font or icon set bundled in the binary, with its license.
pub struct Bundled {
  pub name: &'static str,
  /// The project's home page.
  pub home: &'static str,
  /// The license's SPDX identifier.
  pub license: &'static str,
  pub text: &'static str,
}

/// The fonts and icons Rivet bundles.
pub const BUNDLED: [Bundled; 2] = [
  Bundled {
    name: "IBM Plex Sans, IBM Plex Mono",
    home: "https://github.com/IBM/plex",
    license: "OFL-1.1",
    text: include_str!("../assets/fonts/LICENSE.txt"),
  },
  Bundled {
    name: "Lucide",
    home: "https://lucide.dev",
    license: "ISC",
    text: include_str!("../credits/LICENSE-LUCIDE"),
  },
];

impl Shell {
  /// The credits page, opened from the settings: Rivet's author with links
  /// to their GitHub, the bundled fonts and icons with their licenses shown
  /// on request, and the way to the licenses page.
  pub(crate) fn render_credits(&self, cx: &mut Context<Self>) -> AnyElement {
    let palette = Palette::new(cx);
    let links = h_flex()
      .gap_2()
      .child(self.link_button("author-profile", text::github_profile(), PROFILE, cx))
      .child(self.link_button("source-code", text::source_code(), REPOSITORY, cx))
      .child(self.link_button("report-problem", text::report_problem(), ISSUES, cx));
    let author = setting_row(
      text::made_by(AUTHOR),
      vec![setting_hint(text::rivet_license(), palette)],
      links,
    );
    let bundled = BUNDLED
      .iter()
      .enumerate()
      .map(|(index, bundled)| {
        let key = SharedString::from(format!("bundled-license-{index}"));
        let mut details = vec![
          div()
            .text_small()
            .text_color(palette.muted_text)
            .child(bundled.license)
            .into_any_element(),
        ];

        details.extend(self.license_text(&key, bundled.text, palette, cx));

        setting_row(
          bundled.name.to_string(),
          details,
          h_flex()
            .gap_2()
            .child(self.link_button(
              SharedString::from(format!("bundled-home-{index}")),
              text::source_code(),
              bundled.home,
              cx,
            ))
            .child(self.license_toggle(key, cx)),
        )
      })
      .collect();
    let libraries = setting_row(
      text::libraries(),
      vec![setting_hint(
        text::libraries_summary(crate_count()),
        palette,
      )],
      Button::new("open-licenses")
        .label(text::view_licenses())
        .small()
        .on_click(cx.listener(|this, _, _, cx| this.dispatch(Msg::LicensesPressed, cx))),
    );
    let page = v_flex()
      .w_full()
      .max_w(spec(SETTINGS_MAX_WIDTH))
      .mx_auto()
      .p(spec(MAIN_PADDING))
      .gap_4()
      .child(heading(
        "close-credits",
        text::credits(),
        Msg::CreditsClosed,
        cx,
      ))
      .child(settings_section(text::rivet(), None, vec![author], palette))
      .child(settings_section(
        text::fonts_and_icons(),
        None,
        bundled,
        palette,
      ))
      .child(settings_section(
        text::libraries(),
        None,
        vec![libraries],
        palette,
      ));

    v_flex()
      .id("credits-page")
      .size_full()
      .child(
        v_flex()
          .size_full()
          .child(page)
          .overflow_y_scrollbar()
          .id("credits-scroll"),
      )
      .test_support()
      .into_any_element()
  }

  /// The licenses page: a search over every crate Rivet is built from, by
  /// name, beside the license of the one chosen in a pane that starts
  /// [`DETAILS_SHARE`] of the width and keeps whatever width it is dragged
  /// to.
  pub(crate) fn render_licenses(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
    let palette = Palette::new(cx);
    let pixels = |size: f32| spec(size).to_pixels(window.rem_size());
    let content = window.viewport_size().width - pixels(2. * MAIN_PADDING);
    let pane_width = (content * DETAILS_SHARE).max(pixels(DETAILS_MIN_WIDTH));
    let chosen = self.state.license.as_deref().and_then(find);
    let count = matching(&self.license_search.read(cx).value()).len();
    let search = div()
      .id("license-search")
      .w(spec(SEARCH_WIDTH))
      .child(
        Input::new(&self.license_search)
          .small()
          .prefix(Icon::new(IconName::Search))
          .cleanable(true),
      )
      .test_support();
    let rows = uniform_list(
      "license-rows",
      count,
      cx.processor(|this, range: Range<usize>, _, cx| {
        let palette = Palette::new(cx);
        let found = matching(&this.license_search.read(cx).value());
        let chosen = this.state.license.clone();

        found
          .get(range.clone())
          .unwrap_or_default()
          .iter()
          .zip(range)
          .map(|(&index, row)| license_row(index, row, chosen.as_deref(), palette, cx))
          .collect()
      }),
    )
    .size_full();
    let list = v_flex()
      .id("license-list")
      .size_full()
      .min_w_0()
      .bg(palette.panel)
      .border_1()
      .border_color(palette.border)
      .rounded(spec(PANE_RADIUS))
      .overflow_hidden()
      .map(|list| match count {
        0 => list.child(
          div()
            .p_4()
            .text_color(palette.muted_text)
            .child(text::no_license_matches()),
        ),
        _ => list.child(rows),
      })
      .test_support();
    let details = resizable_panel()
      .visible(chosen.is_some())
      .size(pane_width)
      .size_range(pixels(DETAILS_MIN_WIDTH)..Pixels::MAX)
      .children(chosen.map(|(krate, license)| {
        div()
          .size_full()
          .pl_3()
          .child(license_details(krate, license, palette, cx))
      }));
    let panes = h_resizable("license-panes")
      .with_state(&self.license_panes)
      .child(
        resizable_panel()
          .size_range(pixels(LIST_MIN_WIDTH)..Pixels::MAX)
          .child(list),
      )
      .child(details);

    v_flex()
      .id("licenses-page")
      .size_full()
      .p(spec(MAIN_PADDING))
      .gap_3()
      .child(heading(
        "close-licenses",
        text::licenses_title(),
        Msg::LicensesClosed,
        cx,
      ))
      .child(search)
      .child(div().flex().flex_1().min_h_0().child(panes))
      .test_support()
      .into_any_element()
  }

  /// A small button labelled `label` that opens `url` in the browser.
  fn link_button(
    &self,
    id: impl Into<SharedString>,
    label: String,
    url: &str,
    cx: &mut Context<Self>,
  ) -> Button {
    let url = url.to_string();

    Button::new(id.into())
      .label(label)
      .small()
      .on_click(cx.listener(move |this, _, _, cx| {
        this.dispatch(Msg::LinkClicked(url.clone()), cx);
      }))
  }

  /// Show license or Hide license, for the license text under `key`.
  fn license_toggle(&self, key: SharedString, cx: &mut Context<Self>) -> Button {
    let shown = self.shown_licenses.contains(&key);
    let label = if shown {
      text::hide_license()
    } else {
      text::show_license()
    };

    Button::new(SharedString::from(format!("toggle-{key}")))
      .label(label)
      .small()
      .on_click(cx.listener(move |this, _, _, cx| {
        if !this.shown_licenses.remove(&key) {
          this.shown_licenses.insert(key.clone());
        }

        cx.notify();
      }))
  }

  /// `text` in the code font when the license under `key` is shown.
  fn license_text(
    &self,
    key: &SharedString,
    text: &str,
    palette: Palette,
    cx: &mut Context<Self>,
  ) -> Option<AnyElement> {
    if !self.shown_licenses.contains(key) {
      return None;
    }

    Some(
      license_block(text, palette, cx)
        .id(key.clone())
        .mt_2()
        .test_support()
        .into_any_element(),
    )
  }
}

/// A page's heading: Back, sending `closed`, beside `title`.
fn heading(
  id: &'static str,
  title: String,
  closed: Msg,
  cx: &mut Context<Shell>,
) -> impl IntoElement {
  h_flex()
    .gap_3()
    .items_center()
    .child(
      Button::new(id)
        .label(text::back())
        .icon(IconName::ArrowLeft)
        .on_click(cx.listener(move |this, _, _, cx| this.dispatch(closed.clone(), cx))),
    )
    .child(
      div()
        .text_xl()
        .font_weight(FontWeight::SEMIBOLD)
        .child(title),
    )
}

/// The crate at `index` in [`crates`], shown as row `row` of the licenses
/// list: its name and version over its license, then License, which shows
/// the license in the pane, and Repository. The row itself does nothing when
/// clicked.
fn license_row(
  index: usize,
  row: usize,
  chosen: Option<&str>,
  palette: Palette,
  cx: &mut Context<Shell>,
) -> AnyElement {
  let (krate, license) = crates()[index];
  let key = krate.key();
  let selected = chosen == Some(key.as_str());
  let source = krate.source();
  let chosen_key = key.clone();
  let names = v_flex()
    .flex_1()
    .min_w_0()
    .gap_0p5()
    .child(
      div()
        .truncate()
        .font_weight(FontWeight::MEDIUM)
        .child(key.clone()),
    )
    .child(
      div()
        .truncate()
        .text_small()
        .text_color(palette.muted_text)
        .child(license.name.clone()),
    );
  let buttons = h_flex()
    .flex_none()
    .gap_2()
    .child(
      Button::new(SharedString::from(format!("license-row-{row}-license")))
        .label(text::license_button())
        .small()
        .on_click(cx.listener(move |this, _, _, cx| {
          this.dispatch(Msg::LicenseChosen(chosen_key.clone()), cx);
        })),
    )
    .child(
      Button::new(SharedString::from(format!("license-row-{row}-repository")))
        .label(text::repository())
        .small()
        .on_click(cx.listener(move |this, _, _, cx| {
          this.dispatch(Msg::LinkClicked(source.clone()), cx);
        })),
    );

  h_flex()
    .id(SharedString::from(format!("license-row-{row}")))
    .w_full()
    .h(spec(LICENSE_ROW_HEIGHT))
    .px_4()
    .gap_3()
    .items_center()
    .when(row > 0, |line| {
      line.border_t_1().border_color(palette.border)
    })
    .when(selected, |line| line.bg(palette.row_selected))
    .child(names)
    .child(buttons)
    .test_support()
    .into_any_element()
}

/// The pane showing `krate`'s license: its name and license with
/// Repository and closing the pane, over the license text, which scrolls.
fn license_details(
  krate: &Crate,
  license: &License,
  palette: Palette,
  cx: &mut Context<Shell>,
) -> AnyElement {
  let source = krate.source();
  let close = Button::new("close-license")
    .icon(IconName::Close)
    .small()
    .flex_none()
    .tooltip(text::hide_license())
    .accessibility_label(text::hide_license())
    .on_click(cx.listener(|this, _, _, cx| this.dispatch(Msg::LicenseDismissed, cx)));
  let head = h_flex()
    .flex_none()
    .items_start()
    .gap_3()
    .px_5()
    .py_4()
    .border_b_1()
    .border_color(palette.border)
    .child(
      v_flex()
        .flex_1()
        .min_w_0()
        .gap_1()
        .child(
          div()
            .truncate()
            .text_lg()
            .font_weight(FontWeight::SEMIBOLD)
            .child(krate.key()),
        )
        .child(
          div()
            .text_small()
            .text_color(palette.muted_text)
            .child(license.name.clone()),
        ),
    )
    .child(
      Button::new("license-repository")
        .label(text::repository())
        .small()
        .flex_none()
        .on_click(cx.listener(move |this, _, _, cx| {
          this.dispatch(Msg::LinkClicked(source.clone()), cx);
        })),
    )
    .child(close);
  let body = v_flex().flex_1().min_h_0().child(
    license_block(&license.text, palette, cx)
      .p_5()
      .bg(palette.panel)
      .overflow_y_scrollbar()
      .id("license-text"),
  );

  v_flex()
    .id("license-details")
    .size_full()
    .min_w_0()
    .overflow_hidden()
    .bg(palette.panel)
    .border_1()
    .border_color(palette.border)
    .rounded(spec(PANE_RADIUS))
    .child(head)
    .child(body)
    .test_support()
    .into_any_element()
}

/// `text`, a license, in the code font on the code background.
pub(crate) fn license_block(text: &str, palette: Palette, cx: &mut gpui_kit::App) -> gpui_kit::Div {
  let mono = Theme::global(cx).mono_font_family.clone();

  div()
    .p_2()
    .font_family(mono)
    .text_small()
    .bg(palette.code)
    .child(SharedString::from(text.to_string()))
}

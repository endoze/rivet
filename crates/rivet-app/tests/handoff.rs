mod support;

use futures::channel::mpsc::unbounded;
use gpui_kit::{AppContext as _, TestAppContext};
use rivet_core::handoff::Request;
use rivet_core::{Command, Msg, State};
use support::open_shell;
use thunderstore_engine::ecosystem::Ecosystem;

#[gpui_kit::test]
fn a_later_launch_brings_the_window_to_the_front(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);

  let (commands, _sent) = unbounded::<Command>();
  let (answers, inbox) = unbounded::<Msg>();
  let (window, _) = open_shell(cx, State::new(Ecosystem::bundled()), commands, inbox);
  let active = |cx: &mut TestAppContext| {
    cx.update_window(window, |_, window, _| window.is_window_active())
      .unwrap()
  };

  cx.run_until_parked();

  assert!(!active(cx), "the window started at the front");

  answers
    .unbounded_send(Msg::HandedOff(Request::default()))
    .unwrap();
  cx.run_until_parked();

  assert!(active(cx), "the window did not come to the front");
}

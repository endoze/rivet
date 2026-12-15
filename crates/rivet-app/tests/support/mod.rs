//! Fixtures shared by Rivet's UI tests.

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use gpui_kit::{AnyWindowHandle, AppContext as _, Entity, TestAppContext, WindowOptions};
use rivet_app::Shell;
use rivet_core::{Command, Msg, State};

/// Opens Rivet's window on `state` through `gpui_kit::open_window`, as `main`
/// does, and waits until it is open. Panics if the window fails to open.
pub fn open_shell(
  cx: &mut TestAppContext,
  state: State,
  commands: UnboundedSender<Command>,
  inbox: UnboundedReceiver<Msg>,
) -> (AnyWindowHandle, Entity<Shell>) {
  let opening = cx.update(|cx| {
    gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
      cx.new(|cx| Shell::new(state, commands, inbox, window, cx))
    })
  });

  cx.foreground_executor()
    .block_test(opening)
    .expect("open test window")
}

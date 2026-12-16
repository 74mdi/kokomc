//! The floor: the smallest Slint window this build can put on screen.
//!
//! It exists to answer one question with a number: how much of kokomc's time to a window is
//! Slint itself and how much is this UI. Not shipped, not referenced by the app.
// The inline macro is deprecated in favour of a build script; this example has no build
// script and is not shipped, so the deprecation is allowed here rather than adding one.
#![allow(deprecated)]

use slint::ComponentHandle;

slint::slint! {
    export component MinWindow inherits Window {
        width: 640px;
        height: 420px;
        background: #1b1b1b;
        Text {
            text: "kokomc";
            color: #e8e8e8;
            font-size: 14px;
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let w = MinWindow::new()?;
    w.run()
}

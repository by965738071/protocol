use slint::PlatformError;

slint::include_modules!();
fn main() -> Result<(), PlatformError> {
    let app = MyWindow::new()?;

    app.window().dispatch_event(slint::platform::WindowEvent::KeyPressed {  slint::platform::Key::Alt.into() });
    app.run();

    Ok(())
}

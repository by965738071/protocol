use enigo::{
    Direction::Click,
    Enigo, Key, Keyboard, Settings,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    // Paste
    enigo.key(Key::Control, Click)?;
    enigo.key(Key::Unicode('v'), Click)?;
    enigo.key(Key::Control, Click)?;
    enigo.key(Key::Return, Click)?;
    Ok(())
}

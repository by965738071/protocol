use anyhow::Result;
use rusqlite::Connection;
#[derive(Debug)]
struct Person {
    id: i32,
    name: String,
    data: Option<Vec<u8>>,
}

fn main() -> Result<()> {
    Ok(())
}

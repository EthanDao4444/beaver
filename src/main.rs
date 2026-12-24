mod document;
mod error;

use document::{BlockKind, Document, block_label};
use error::AppError;

fn main() -> Result<(), AppError> {
    let mut doc = Document::new();

    doc.insert_block(
        0,
        BlockKind::SceneHeading,
        String::from("EXT. PORCH - NIGHT"),
    )?;
    doc.insert_block(
        1,
        BlockKind::Action,
        String::from("A phone lights up on the step."),
    )?;
    doc.insert_block(2, BlockKind::Character, String::from("RAF"))?;
    doc.insert_block(3, BlockKind::Dialogue, String::from("I'm already inside."))?;
    doc.insert_block(
        4,
        BlockKind::Action,
        String::from("The porch light goes out."),
    )?;

    for block in doc.blocks() {
        println!("{:?}, {}: {}", block.id(), block_label(block), block.text());
    }

    Ok(())
}

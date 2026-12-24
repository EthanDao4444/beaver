#[derive(Debug)]
enum BlockKind {
    SceneHeading,
    Action,
    Character,
    Dialogue,
}

struct Block {
    kind: BlockKind,
    text: String,
}

fn block_label(block: &Block) -> &str {
    match block.kind {
        BlockKind::SceneHeading => "SCENE",
        BlockKind::Action => "ACTION",
        BlockKind::Character => "CHARACTER",
        BlockKind::Dialogue => "DIALOGUE",
    }
}

fn main() {
    let blocks = vec![
        Block {
            kind: BlockKind::SceneHeading,
            text: String::from("EXT. PORCH - NIGHT"),
        },
        Block {
            kind: BlockKind::Action,
            text: String::from("A phone lights up on the step."),
        },
        Block {
            kind: BlockKind::Character,
            text: String::from("RAF"),
        },
        Block {
            kind: BlockKind::Dialogue,
            text: String::from("I'm already inside."),
        },
        Block {
            kind: BlockKind::Action,
            text: String::from("The porch light goes out."),
        },
    ];

    for block in &blocks {
        println!("{}: {}", block_label(block), block.text);
    }
    for block in &blocks {
        println!("{}: {}", block_label(block), block.text);
    }
}

// testing suite
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_block_returns_correct_label() {
        let block = Block {
            kind: BlockKind::Action,
            text: String::from("Test action here."),
        };

        assert_eq!(block_label(&block), "ACTION");
    }
}

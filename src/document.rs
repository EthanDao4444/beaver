#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct BlockId(u64);

#[derive(Debug, PartialEq, Eq)]
pub enum BlockKind {
    SceneHeading,
    Action,
    Character,
    Dialogue,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Block {
    id: BlockId,
    kind: BlockKind,
    text: String,
}

impl Block {
    fn new(id: BlockId, kind: BlockKind, text: String) -> Self {
        Self { id, kind, text }
    }

    pub fn id(&self) -> BlockId {
        self.id
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

pub struct Document {
    blocks: Vec<Block>,
    last_block_id: BlockId,
}

impl Document {
    pub fn new() -> Self {
        Self {
            blocks: vec![],
            last_block_id: BlockId(0),
        }
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn find_block(&self, id: BlockId) -> Option<&Block> {
        self.blocks.iter().find(|block| block.id == id)
    }

    pub fn find_block_index(&self, id: BlockId) -> Option<usize> {
        for (idx, block) in self.blocks.iter().enumerate() {
            if block.id() == id {
                return Some(idx);
            }
        }
        None
    }

    pub fn insert_block(
        &mut self,
        index: usize,
        kind: BlockKind,
        text: String,
    ) -> Result<BlockId, &'static str> {
        if index > self.blocks.len() {
            Err("Invalid index")
        } else {
            let id = assign_block_id(&mut self.last_block_id);
            self.blocks.insert(index, Block::new(id, kind, text));
            Ok(id)
        }
    }

    pub fn delete_block(&mut self, id: BlockId) -> Result<Block, &'static str> {
        match self.find_block_index(id) {
            None => Err("Block not found"),
            Some(idx) => Ok(self.blocks.remove(idx)),
        }
    }

    pub fn move_block(&mut self, id: BlockId, new_index: usize) -> Result<(), &'static str> {
        if new_index >= self.blocks.len() {
            return Err("Invalid index");
        }
        match self.find_block_index(id) {
            None => Err("Block not found"),
            Some(idx) => {
                let removed_block = self.blocks.remove(idx);
                self.blocks.insert(new_index, removed_block);
                Ok(())
            }
        }
    }

}

pub fn block_label(block: &Block) -> &str {
    match block.kind {
        BlockKind::SceneHeading => "SCENE",
        BlockKind::Action => "ACTION",
        BlockKind::Character => "CHARACTER",
        BlockKind::Dialogue => "DIALOGUE",
    }
}

fn assign_block_id(id: &mut BlockId) -> BlockId {
    id.0 += 1;
    *id
}

// document testing suite
#[cfg(test)]
mod tests {
    use super::*;

    fn sample_document() -> Document {
        let mut doc = Document::new();

        doc.insert_block(0, BlockKind::SceneHeading, "Heading 1".into())
            .unwrap();
        doc.insert_block(1, BlockKind::Action, "Action 1".into())
            .unwrap();
        doc.insert_block(2, BlockKind::Action, "Character 1".into())
            .unwrap();
        doc.insert_block(3, BlockKind::Dialogue, "Dialogue 1".into())
            .unwrap();
        doc.insert_block(1, BlockKind::Action, "Action 2".into())
            .unwrap();

        doc
    }

    #[test]
    fn print_block_returns_correct_label() {
        let mut id = BlockId(0);
        let block = Block {
            id: assign_block_id(&mut id),
            kind: BlockKind::Action,
            text: String::from("Test action here."),
        };

        assert_eq!(block_label(&block), "ACTION");
    }

    #[test]
    fn distinct_ids() {
        let mut id = BlockId(0);
        let block1 = Block {
            id: assign_block_id(&mut id),
            kind: BlockKind::Action,
            text: String::from("Action 1"),
        };

        let block2 = Block {
            id: assign_block_id(&mut id),
            kind: BlockKind::Action,
            text: String::from("Action 2"),
        };

        assert_ne!(block1.id, block2.id);
    }

    #[test]
    fn insert_block_empty_document_success() {
        let mut doc = Document::new();
        let res = doc.insert_block(0, BlockKind::SceneHeading, String::from("Test heading"));

        // assert return value
        assert_eq!(res, Ok(BlockId(1)));

        // assert length
        assert_eq!(doc.blocks.len(), 1);

        // assert individual properties
        let expected = Block {
            id: BlockId(1),
            kind: BlockKind::SceneHeading,
            text: String::from("Test heading"),
        };

        assert_eq!(doc.blocks[0], expected);
        assert_eq!(doc.last_block_id, BlockId(1));
    }

    #[test]
    fn insert_block_between_existing_blocks_success() {
        let mut doc = Document::new();
        doc.insert_block(0, BlockKind::SceneHeading, String::from("Heading"))
            .expect("First insert should succeed");
        doc.insert_block(1, BlockKind::Action, String::from("Action"))
            .expect("Second insert should succeed");

        // insert between existing blocks
        let res = doc.insert_block(
            1,
            BlockKind::Character,
            String::from("Character between Heading and Action"),
        );

        // assert return value
        assert_eq!(res, Ok(BlockId(3)));

        // should have 3 elements in the vector
        assert_eq!(doc.blocks.len(), 3);

        let expected = vec![
            Block {
                id: BlockId(1),
                kind: BlockKind::SceneHeading,
                text: String::from("Heading"),
            },
            Block {
                id: BlockId(3),
                kind: BlockKind::Character,
                text: String::from("Character between Heading and Action"),
            },
            Block {
                id: BlockId(2),
                kind: BlockKind::Action,
                text: String::from("Action"),
            },
        ];

        assert_eq!(doc.blocks, expected);
    }

    #[test]
    fn insert_block_beyond_vector_length() {
        let mut doc = Document::new();
        doc.insert_block(0, BlockKind::SceneHeading, String::from("Heading"))
            .expect("First insert should succeed");
        // out of bounds
        let res = doc.insert_block(2, BlockKind::Action, String::from("Invalid Action Index"));

        assert_eq!(res, Err("Invalid index"));
    }

    #[test]
    fn find_block_existing_id() {
        let mut doc = Document::new();
        doc.insert_block(0, BlockKind::SceneHeading, String::from("Heading"))
            .expect("Insert should succeed");
        doc.insert_block(1, BlockKind::Action, String::from("Action"))
            .expect("Insert should succeed");

        let block = doc
            .find_block(BlockId(1))
            .expect("Inserted block should exist");

        assert_eq!(block.id, BlockId(1));
    }

    #[test]
    fn find_block_nonexistent_id() {
        let mut doc = Document::new();
        doc.insert_block(0, BlockKind::SceneHeading, String::from("Heading"))
            .expect("Insert should succeed");
        doc.insert_block(1, BlockKind::Action, String::from("Action"))
            .expect("Insert should succeed");

        // test missing ID
        let block = doc.find_block(BlockId(999));

        assert!(block.is_none());
    }
}

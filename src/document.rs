#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct BlockId(u64);

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BlockKind {
    SceneHeading,
    Action,
    Character,
    Dialogue,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Block {
    id: BlockId,
    kind: BlockKind,
    text: String,
}

// errors for tests
#[derive(Debug, PartialEq, Eq)]
pub enum DocumentError {
    BlockNotFound(BlockId),
    IndexOutOfBounds(usize),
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

#[derive(Debug, PartialEq, Eq, Clone)]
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
    ) -> Result<BlockId, DocumentError> {
        if index > self.blocks.len() {
            return Err(DocumentError::IndexOutOfBounds(index));
        } else {
            let id = assign_block_id(&mut self.last_block_id);
            self.blocks.insert(index, Block::new(id, kind, text));
            Ok(id)
        }
    }

    pub fn delete_block(&mut self, id: BlockId) -> Result<Block, DocumentError> {
        match self.find_block_index(id) {
            None => Err(DocumentError::BlockNotFound(id)),
            Some(idx) => Ok(self.blocks.remove(idx)),
        }
    }

    pub fn move_block(&mut self, id: BlockId, new_index: usize) -> Result<(), DocumentError> {
        if new_index >= self.blocks.len() {
            return Err(DocumentError::IndexOutOfBounds(new_index));
        }
        match self.find_block_index(id) {
            None => Err(DocumentError::BlockNotFound(id)),
            Some(idx) => {
                let removed_block = self.blocks.remove(idx);
                self.blocks.insert(new_index, removed_block);
                Ok(())
            }
        }
    }

    pub fn outline(&self) -> Vec<&Block> {
        return self.blocks
            .iter()
            .filter(|block| block.kind == BlockKind::SceneHeading)
            .collect();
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

#[cfg(test)]
mod tests;
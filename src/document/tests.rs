// document testing suite
#[cfg(test)]
use super::*;

fn sample_document() -> Document {
    let mut doc = Document::new();

    doc.insert_block(0, BlockKind::SceneHeading, "Heading 1".into())
        .unwrap();
    doc.insert_block(1, BlockKind::Action, "Action 1".into())
        .unwrap();
    doc.insert_block(2, BlockKind::Character, "Character 1".into())
        .unwrap();
    doc.insert_block(3, BlockKind::Dialogue, "Dialogue 1".into())
        .unwrap();
    doc.insert_block(4, BlockKind::Action, "Action 2".into())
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

//// INSERT BLOCK TESTS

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

    assert_eq!(res, Err(DocumentError::IndexOutOfBounds(2)));
}

#[test]
fn insert_block_after_deletion() {
    let mut doc = sample_document();

    let deleted_id = doc.blocks().last().unwrap().id();
    doc.delete_block(deleted_id).unwrap();

    let new_id = doc
        .insert_block(doc.blocks().len(), BlockKind::Action, "New action".into())
        .unwrap();

    assert_ne!(new_id, deleted_id);
    assert!(doc.find_block(deleted_id).is_none());
    assert!(doc.find_block(new_id).is_some());
}

//// FIND BLOCK TESTS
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

//// DELETE BLOCK TESTS

#[test]
fn delete_block_existing() {
    let mut doc = sample_document();
    let doc_len = doc.blocks().len();

    // delete first element
    let id = doc.blocks()[0].id();

    doc.delete_block(id).unwrap();

    assert_eq!(doc.blocks().len(), doc_len - 1);
    assert!(doc.find_block(id).is_none());
}

#[test]
fn delete_block_nonexistent() {
    let mut doc = sample_document();
    assert_eq!(doc.delete_block(BlockId(999)), Err(DocumentError::BlockNotFound(BlockId(999))));
}

//// MOVE BLOCK TESTS

#[test]
fn move_block_forward() {
    let mut doc = sample_document();

    let heading_id = doc.blocks()[0].id();
    let action_id = doc.blocks()[1].id();

    let res = doc.move_block(heading_id, 1);

    assert_eq!(res, Ok(()));
    assert_eq!(doc.blocks()[0].id(), action_id);
    assert_eq!(doc.blocks()[1].id(), heading_id);
}

#[test]
fn move_block_backward() {
    let mut doc = sample_document();

    let heading_id = doc.blocks()[0].id();
    let action_id = doc.blocks()[1].id();

    let res = doc.move_block(action_id, 0);

    assert_eq!(res, Ok(()));
    assert_eq!(doc.blocks()[0].id(), action_id);
    assert_eq!(doc.blocks()[1].id(), heading_id);
}

#[test]
fn move_block_same_idx() {
    let mut doc = sample_document();

    let heading_id = doc.blocks()[0].id();

    let res = doc.move_block(heading_id, 0);

    assert_eq!(res, Ok(()));
    assert_eq!(doc.blocks()[0].id(), heading_id);
}

#[test]
fn move_block_invalid_idx() {
    let mut doc = sample_document();
    let heading_id = doc.blocks()[0].id();
    assert_eq!(doc.move_block(heading_id, 999), Err(DocumentError::IndexOutOfBounds(999)));
}

#[test]
fn move_block_nonexistent() {
    let mut doc = sample_document();
    let nonexistent_id = BlockId(999);
    assert_eq!(doc.move_block(nonexistent_id, 0), Err(DocumentError::BlockNotFound(nonexistent_id)));
}

//// OUTLINE TESTS
#[test]
fn outline_empty_doc() {
    let doc = Document::new();
    assert_eq!(doc.outline().len(), 0);
}

#[test]
fn outline_excludes_nonheader_blocks() {
    let doc = sample_document();
    let outline = doc.outline();

    assert_eq!(outline.len(), 1);    
    assert_eq!(outline[0].kind, BlockKind::SceneHeading);
    assert_eq!(outline[0].text, "Heading 1");
}

#[test]
fn outline_maintains_heading_order() {
    let mut doc = sample_document();
    doc.insert_block(1, BlockKind::SceneHeading, "Heading 2".into()).unwrap();

    let outline = doc.outline();

    assert_eq!(outline.len(), 2);

    assert_eq!(outline[0].kind, BlockKind::SceneHeading);
    assert_eq!(outline[1].kind, BlockKind::SceneHeading);

    assert_eq!(outline[0].text, "Heading 1");
    assert_eq!(outline[1].text, "Heading 2");
}

#[test]
fn outline_same_headings_unique_ids() {
    let mut doc = sample_document();
    doc.insert_block(1, BlockKind::SceneHeading, "Heading 1".into()).unwrap();

    let outline = doc.outline();
    assert_ne!(outline[0].id(), outline[1].id())
}

#[test]
fn outline_move_heading_changes_outline_order() {
    let mut doc = sample_document();
    let id = doc.insert_block(2, BlockKind::SceneHeading, "Heading 2".into()).unwrap();
    
    let outline = doc.outline();

    assert_eq!(outline[0].text, "Heading 1");
    assert_eq!(outline[1].text, "Heading 2");

    // move the second heading first in the outline
    assert_eq!(doc.move_block(id, 0), Ok(()));
    let outline = doc.outline();
    assert_eq!(outline[0].text, "Heading 2");
    assert_eq!(outline[1].text, "Heading 1");
}

#[test]
fn outline_delete_heading() {
    let mut doc = sample_document();
    doc.delete_block(doc.blocks()[0].id());

    assert_eq!(doc.outline().len(), 0);
}

#[test]
fn outline_check_equality() {
    let doc = sample_document();
    let original = doc.clone();
    let _ = doc.outline();

    assert_eq!(doc, original);
}
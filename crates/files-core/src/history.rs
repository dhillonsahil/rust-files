use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum UndoableOp {
    Rename {
        old_path: PathBuf,
        new_path: PathBuf,
    },
    Move {
        moves: Vec<(PathBuf, PathBuf)>,
    },
    Copy {
        created: Vec<PathBuf>,
    },
    Create {
        created: Vec<PathBuf>,
    },
}

#[derive(Debug, Default)]
pub struct OperationHistory {
    undo_stack: Vec<UndoableOp>,
    redo_stack: Vec<UndoableOp>,
}

impl OperationHistory {
    pub fn push(&mut self, op: UndoableOp) {
        self.undo_stack.push(op);
        if self.undo_stack.len() > 64 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn pop_undo(&mut self) -> Option<UndoableOp> {
        self.undo_stack.pop()
    }

    pub fn push_redo(&mut self, op: UndoableOp) {
        self.redo_stack.push(op);
    }

    pub fn pop_redo(&mut self) -> Option<UndoableOp> {
        self.redo_stack.pop()
    }

    pub fn push_undo_only(&mut self, op: UndoableOp) {
        self.undo_stack.push(op);
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

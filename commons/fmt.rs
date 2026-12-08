use std::fmt;

pub struct Tree<T> {
    pub value: T,
    pub children: Vec<Tree<T>>,
}

impl<T> Tree<T> {
    pub fn leaf(value: T) -> Tree<T> {
        Tree {
            value,
            children: Vec::new(),
        }
    }
}

impl<T: fmt::Display> fmt::Display for Tree<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{}", self.value)?;
        self.write_children(f, "")
    }
}

impl<T: fmt::Display> Tree<T> {
    fn write_children(&self, f: &mut fmt::Formatter, indent: &str) -> fmt::Result {
        for (i, child) in self.children.iter().enumerate() {
            let (branch, continuation) = if i + 1 == self.children.len() {
                ("└─ ", "   ")
            } else {
                ("├─ ", "│  ")
            };

            writeln!(f, "{indent}{branch}{}", child.value)?;
            child.write_children(f, &format!("{indent}{continuation}"))?;
        }

        Ok(())
    }
}

//! Notes that say how a list becomes the array a call or a name wants.

use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

use super::Body;

impl<'db> Body<'db> {
    /// How the list `node`, written `value`, whose items are `item`s, becomes an array of the
    /// element type and the rank `wanted`; `None` above two dimensions.
    pub(super) fn array_note(
        &self,
        (node, value): (NodeId, &str),
        (element, rank): (Type<'db>, u32),
        item: Type<'db>,
    ) -> Option<String> {
        match rank {
            1 => self.list_note(value, element, item),
            2 => self.rows_note(node, value, element, item),
            _ => None,
        }
    }

    /// How the list written `value`, whose items are `item`s, becomes an array of `element`s.
    fn list_note(&self, value: &str, element: Type<'db>, item: Type<'db>) -> Option<String> {
        let any = matches!(element.kind(self.db), TypeKind::Parameter { .. });
        let numbers = self.is_arithmetic_number(item);
        if element == item || any && numbers {
            Some(format!("an array is made from a list: `Array({value})`"))
        } else if self.is_arithmetic_number(element) && numbers {
            Some(format!(
                "an array is made from a list: `Array({value}).astype({})`",
                self.show(element)
            ))
        } else {
            None
        }
    }

    /// How the list `node`, written `value`, whose items are `row`s, becomes an array of `element`s
    /// with a row for each: a list of lists or of tuples of numbers, such as the corners of a
    /// polygon.
    fn rows_note(
        &self,
        node: NodeId,
        value: &str,
        element: Type<'db>,
        row: Type<'db>,
    ) -> Option<String> {
        let (columns, item) = match row.kind(self.db) {
            TypeKind::List(item) => (0, *item),
            TypeKind::Tuple(items) => {
                let &first = items.first()?;
                let alike = items.iter().all(|&item| item == first);
                alike.then_some((items.len(), first))?
            }
            _ => return None,
        };
        if columns == 0 || self.tree.kind(node) == SyntaxKind::List {
            return self.list_note(value, element, item);
        }
        let numbers = self.is_arithmetic_number(element) && self.is_arithmetic_number(item);
        if columns != 2 || !numbers {
            return None;
        }
        let (x, y) = if element == item {
            ("x".to_owned(), "y".to_owned())
        } else {
            let name = self.show(element);
            (format!("{name}(x)"), format!("{name}(y)"))
        };
        Some(format!(
            "an array is made from lists of numbers: `Array([[{x}, {y}] for x, y in {value}])`"
        ))
    }
}

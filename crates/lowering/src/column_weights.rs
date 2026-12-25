//! pandas's exponentially weighted reductions of a column (roadmap 3.13.62):
//! `a.ewm(span=10).mean()`, `sum`, `var` and `std`.
//!
//! The loops are in the library's `<std>/frame_weights.byn`, which take the column as `f64`s with NaN
//! where nothing is there.

use crate::builder::Builder;
use mir::{Constant, Local, Operand, Place, Rvalue};
use syntax::{NodeId, Role};

/// The ways to say how fast the weights fall, in the order pandas and the library number them.
const SPEEDS: [&str; 4] = ["com", "span", "halflife", "alpha"];

impl Builder<'_> {
    /// The call `node` of `method`, `weighted_mean` for `a.ewm(span=10).mean()`, into `place`.
    pub(crate) fn column_weighted(
        &mut self,
        place: Place,
        method: &str,
        array: NodeId,
        node: NodeId,
    ) {
        match self.weighted(&method["weighted_".len()..], array, node) {
            Some(made) => self.assign(place, Rvalue::Use(Operand::Move(Place::from(made))), node),
            None => self.unsupported(node, "this weighted reduction of a column"),
        }
    }

    /// `array.ewm(...).reduction()`, the call `node`. `None` when the library is missing. The
    /// arguments are worked out after the column, in the order `com` or its like, `min_periods`.
    fn weighted(&mut self, reduction: &str, array: NodeId, node: NodeId) -> Option<Local> {
        let (int, float) = (self.int_type(), self.float_type());
        let weights = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value))?;
        let values = self.column_floats(array, node)?;
        let (kind, speed) = (0_usize..)
            .zip(SPEEDS)
            .find_map(|(at, name)| Some((at, self.walk_given(weights, at, name)?)))?;
        // The two numbers are worked out in the order they are written.
        let least = self.walk_given(weights, 4, "min_periods");
        let before = least.filter(|&least| self.starts_before(least, speed));
        let mut held = before.map(|least| self.whole_held(least, node));
        let speed = self.operand_as(speed, float);
        let speed = Place::from(self.held(float, speed, node));
        if let (None, Some(least)) = (held, least) {
            held = Some(self.whole_held(least, node));
        }
        let least = held.unwrap_or_else(|| {
            let zero = Operand::Constant(Constant::integer(int, 0));
            self.held(int, zero, node)
        });
        let kind = Operand::Constant(Constant::integer(int, i128::try_from(kind).ok()?));
        let kind = Place::from(self.held(int, kind, node));
        let decay = self.frame_call("weights_kept", Vec::new(), vec![speed, kind], float, node)?;
        let adjust = self.walk_flag(weights, (5, "adjust"), true);
        let skip = self.walk_flag(weights, (6, "ignore_na"), false);
        let mut read = vec![values, Place::from(decay), Place::from(least)];
        if reduction != "sum" {
            read.push(Place::from(self.held_flag(adjust, node)));
        }
        read.push(Place::from(self.held_flag(skip, node)));
        let function = match reduction {
            "mean" => "weighted_means",
            "sum" => "weighted_sums",
            _ => {
                let bias = self.walk_flag(node, (0, "bias"), false);
                read.push(Place::from(self.held_flag(bias, node)));
                read.push(Place::from(self.held_flag(reduction == "std", node)));
                "weighted_spreads"
            }
        };
        let returns = self.ty(node);
        self.frame_call(function, Vec::new(), read, returns, node)
    }

    /// Whether the expression `first` is written before `second`.
    fn starts_before(&self, first: NodeId, second: NodeId) -> bool {
        self.tree.span(first).start() < self.tree.span(second).start()
    }

    /// A local that holds the whole number `value`, an argument of the call `node`.
    fn whole_held(&mut self, value: NodeId, node: NodeId) -> Local {
        let int = self.int_type();
        let value = self.operand_as(value, int);
        self.held(int, value, node)
    }
}

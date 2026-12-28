use std::collections::HashMap;

use crate::binding::{BindingId, BindingIdGen};
use crate::types::Type;
use crate::value::Value;
use crate::SoraError;

/// The number of single-character insertions, deletions and substitutions
/// needed to turn `a` into `b` (Levenshtein distance).
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();

    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let substitution = diagonal + usize::from(ca != *cb);
            diagonal = row[j + 1];
            row[j + 1] = substitution.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }

    row[b.len()]
}

#[derive(Default)]
pub(crate) struct SemanticEnv {
    names: HashMap<String, BindingId>,
    types: HashMap<BindingId, Type>,
}

impl SemanticEnv {
    pub(crate) fn resolve_name(&self, name: &str) -> Option<BindingId> {
        self.names.get(name).copied()
    }

    /// The defined name closest to `name`, if one is close enough to be a
    /// likely typo.
    pub(crate) fn similar_name(&self, name: &str) -> Option<String> {
        let limit = name.chars().count() / 3;
        self.names
            .keys()
            .filter_map(|candidate| {
                if candidate.to_lowercase() == name.to_lowercase() {
                    return Some((0, candidate));
                }
                let distance = edit_distance(name, candidate);
                (distance <= limit).then_some((distance, candidate))
            })
            .min() // Ties go to the alphabetically first name.
            .map(|(_, candidate)| candidate.clone())
    }

    pub(crate) fn get_type(&self, bid: BindingId) -> Option<Type> {
        self.types.get(&bid).copied()
    }
}

#[derive(Default)]
pub(crate) struct RuntimeEnv {
    values: HashMap<BindingId, Value>,
}

impl RuntimeEnv {
    pub(crate) fn get_value(&self, bid: BindingId) -> Option<Value> {
        self.values.get(&bid).copied()
    }
}

#[derive(Default)]
pub struct Session {
    semantic: SemanticEnv,
    runtime: RuntimeEnv,
    binding_ids: BindingIdGen,
}

impl Session {
    pub(crate) fn register_binding(&mut self, name: String, ty: Type, value: Value) -> BindingId {
        assert_eq!(value.ty(), ty);

        let bid = self.binding_ids.fresh();

        self.semantic.names.insert(name, bid);
        self.semantic.types.insert(bid, ty);
        self.runtime.values.insert(bid, value);

        bid
    }

    pub(crate) fn update_binding(&mut self, bid: BindingId, value: &Value) {
        let ty = self
            .semantic
            .types
            .get(&bid)
            .expect("Compiler error: Missing type.");
        assert_eq!(value.ty(), *ty);
        let cur = self.runtime.values.get_mut(&bid).expect("Missing binding");
        *cur = *value;
    }

    pub(crate) fn semantic(&self) -> &SemanticEnv {
        &self.semantic
    }

    pub(crate) fn runtime(&self) -> &RuntimeEnv {
        &self.runtime
    }
}

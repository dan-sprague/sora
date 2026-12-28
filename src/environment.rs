use std::collections::HashMap;

use crate::SoraError;
use crate::binding::{BindingId, BindingIdGen};
use crate::types::Type;
use crate::value::Value;

#[derive(Default)]
pub(crate) struct SemanticEnv {
    names: HashMap<String, BindingId>,
    types: HashMap<BindingId, Type>,
}

impl SemanticEnv {
    pub(crate) fn resolve_name(&self, name: &str) -> Option<BindingId> {
        self.names.get(name).copied()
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

    pub(crate) fn update_binding(&mut self,bid: BindingId,value: &Value) {
        let ty = self.semantic.types.get(&bid)
            .ok_or(SoraError::UnknownError)?;
        assert_eq!(self.semantic.types)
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

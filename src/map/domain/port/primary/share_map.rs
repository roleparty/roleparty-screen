use crate::map::domain::model::Map;

pub trait ShareMap: Send + Sync {
    fn invoke(&self, map: Map);
}

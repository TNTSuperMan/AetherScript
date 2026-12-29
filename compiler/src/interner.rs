use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdentifierId(u32);

pub struct IdentifierInterner {
    literal_map: HashMap<String, IdentifierId>,
}

impl IdentifierInterner {
    pub fn new() -> Self {
        Self {
            literal_map: HashMap::new(),
        }
    }
    pub fn get_or_insert(&mut self, literal: String) -> IdentifierId {
        debug_assert!(u32::try_from(self.literal_map.len()).is_ok());
        let next_id = IdentifierId(self.literal_map.len() as u32);
        *self.literal_map.entry(literal).or_insert(next_id)
    }
    pub fn get_id(&self, literal: &String) -> Option<IdentifierId> {
        self.literal_map.get(literal).copied()
    }
    pub fn get_name(&self, id: IdentifierId) -> Option<&str> {
        self.literal_map
            .iter()
            .find_map(|(k, v)| if *v == id { Some(k.as_str()) } else { None })
    }
}

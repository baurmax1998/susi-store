use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum FieldType {
    String,
    Integer,
    Float,
    Boolean,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Field {
    pub field_type: FieldType,
    pub required: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TableSchema {
    pub fields: HashMap<String, Field>,
    #[serde(default)]
    pub field_order: Vec<String>,
    #[serde(default)]
    pub primary_key: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Schema {
    pub version: u64,
    pub tables: HashMap<String, TableSchema>,
}

impl Schema {
    pub fn new() -> Self {
        Schema {
            version: 1,
            tables: HashMap::new(),
        }
    }

    pub fn add_table(&mut self, table_name: &str, table_schema: TableSchema) {
        self.tables.insert(table_name.to_string(), table_schema);
    }

    pub fn has_changes(&self, other: &Schema) -> bool {
        self.tables != other.tables
    }

    pub fn increment_version(&mut self) {
        self.version += 1;
    }
}

impl TableSchema {
    pub fn new() -> Self {
        TableSchema {
            fields: HashMap::new(),
            field_order: Vec::new(),
            primary_key: Vec::new(),
        }
    }

    pub fn add_field(&mut self, name: &str, field_type: FieldType, required: bool) {
        self.fields.insert(
            name.to_string(),
            Field {
                field_type,
                required,
            },
        );
        // Track insertion order
        if !self.field_order.contains(&name.to_string()) {
            self.field_order.push(name.to_string());
        }
    }

    pub fn set_primary_key(&mut self, columns: Vec<String>) {
        self.primary_key = columns;
    }
}

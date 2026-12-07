use std::collections::HashMap;
use bson::{Document,Bson,RawBsonRef, RawDocument};

pub struct EasyBsonError{
    pub message:String,
}
#[derive(Debug, Clone)]
pub enum Dynamic{
    UnsignedInteger(u64),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    String(String),
    Map(Map),
    List(Vec<Dynamic>),
    Null,
}
fn parse_raw_bson(value: RawBsonRef<'_>) -> Dynamic {
    match value {
        RawBsonRef::Double(n) => Dynamic::Float(n),
        RawBsonRef::Int32(n) => Dynamic::Integer(n as i64),
        RawBsonRef::Int64(n) => Dynamic::Integer(n),
        RawBsonRef::Boolean(b) => Dynamic::Boolean(b),
        RawBsonRef::String(s) => Dynamic::String(s.to_string()),
        RawBsonRef::Null => Dynamic::Null,

        RawBsonRef::Array(arr) => {
            let mut list = Vec::new();
            for item in arr {
                if let Ok(v) = item {
                    list.push(parse_raw_bson(v));
                }
            }
            Dynamic::List(list)
        }

        RawBsonRef::Document(doc) => {
            let mut map = HashMap::new();
            for kv in doc {
                if let Ok((key, raw)) = kv {
                    map.insert(key.to_string(), parse_raw_bson(raw));
                }
            }
            Dynamic::Map(Map { object: map })
        }

        _ => Dynamic::Null,
    }
}
#[derive(Debug, Clone)]
pub struct Map{
    object:HashMap<String,Dynamic>,
}
impl Map {
    pub fn insert(&mut self, key:String, value:Dynamic) -> (){
        self.object.insert(key, value);
    }
    pub fn remove(&mut self, key:String) -> (){
        self.object.remove(&key);
    }
    pub fn get(&mut self, key:String) -> Dynamic{
        match self.object.get(&key) {
            None => {
                return Dynamic::Null;
            }
            Some(dyn_value) => {
                return  dyn_value.clone();
            }
        }
    }
    pub fn load_from_bytes(bytes: Vec<u8>) -> Result<Map, EasyBsonError> {
        match RawDocument::from_bytes(&bytes) {
            Err(_) => Err(EasyBsonError {
                message: "Error Reading BSON".to_string(),
            }),
            Ok(document) => {
                let mut new_map = HashMap::new();
            
                for item in document {
                    if let Ok((key, raw_value)) = item {
                        new_map.insert(key.to_string(), parse_raw_bson(raw_value));
                    }
                }
            
                Ok(Map { object: new_map })
            }
        }
    }
    pub fn save_as_bytes(&self) -> Result<Vec<u8>, EasyBsonError> {
        // Recursive nested conversion function scoped entirely inside save_as_bytes
        fn to_bson(value: &Dynamic) -> Bson {
            match value {
                Dynamic::Integer(n) => Bson::Int64(*n),
                Dynamic::UnsignedInteger(n) => {
                    if *n <= i64::MAX as u64 {
                        Bson::Int64(*n as i64)
                    } else {
                        Bson::Double(*n as f64)
                    }
                }
                Dynamic::Float(n) => Bson::Double(*n),
                Dynamic::Boolean(b) => Bson::Boolean(*b),
                Dynamic::String(s) => Bson::String(s.clone()),
                Dynamic::Null => Bson::Null,
            
                Dynamic::List(list) => {
                    let arr = list.iter().map(|v| to_bson(v)).collect();
                    Bson::Array(arr)
                }
            
                Dynamic::Map(map) => {
                    let mut doc = Document::new();
                    for (k, v) in &map.object {
                        doc.insert(k.clone(), to_bson(v));
                    }
                    Bson::Document(doc)
                }
            }
        }

        let mut doc = Document::new();
        for (key, value) in &self.object {
            doc.insert(key.clone(), to_bson(value));
        }
        match doc.to_vec() {
            Err(_)=>{
                return Err(EasyBsonError { message: "Unable to serialize object.".to_string() });
            }
            Ok(bytes)=>{
                return Ok(bytes);
            }
        }
    }
    pub fn new() -> Map{
        return Map{
            object: HashMap::new(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let mut map:Map = Map::new();
        let mut nested_map:Map = Map::new();
        map.insert("message".to_string(), Dynamic::String("Hello World".to_string()));
        nested_map.insert("second_message".to_string(), Dynamic::String("Yo Soy Boricua".to_string()));
        map.insert("object".to_string(), Dynamic::Map(nested_map));
        match map.save_as_bytes() {
            Err(_)=>{
                //Do nothing
            },
            Ok(bytes)=>{
                match Map::load_from_bytes(bytes){
                    Err(_)=>{
                        //Do nothing
                    },
                    Ok(mut map_02)=>{
                        match map_02.get("message".to_string()) {
                            Dynamic::String(message)=>{
                                println!("{}",message);
                            },
                            _=>(),
                        }
                        match map_02.get("object".to_string()) {
                            Dynamic::Map(mut nested_map)=>{
                                match nested_map.get("second_message".to_string()) {
                                    Dynamic::String(second_message)=>{
                                        println!("{}",second_message);
                                    },
                                    _=>(),
                                }
                            },
                            _=>(),
                        }
                    },
                }
            }
        }
    }
}
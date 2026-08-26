use std::collections::HashMap;
use bson::{Document,Bson,RawBsonRef, RawDocument};

pub struct EasyBsonError{
    message:String,
}
#[derive(Debug, Clone)]
pub enum Dynamic{
    Number(f64),
    Boolean(bool),
    String(String),
    List(Vec<Dynamic>),
    //Map(Map),
    //MapList(Vec<Map>),
    Null,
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
    pub fn load_from_bytes(bytes:Vec<u8>) -> Result<Map,EasyBsonError>{
        match RawDocument::from_bytes(&bytes) {
            Err(_) => {
                return Err(EasyBsonError { 
                    message: "Error Reading BSON".to_string() 
                });
            },
            Ok(document)=>{
                let mut new_map:HashMap<String,Dynamic> = HashMap::new();
                for item in document{
                    match item {
                        Err(_)=>{
                            //DO nothing
                        },
                        Ok(raw_bson)=>{
                            //TODO: Add element to new_map as type Dynamic
                            let (key,value) = raw_bson;
                            match value {
                                RawBsonRef::Double(double)=>{
                                    new_map.insert(key.to_string(), Dynamic::Number(double));
                                },
                                RawBsonRef::Int32(integer)=>{
                                    new_map.insert(key.to_string(), Dynamic::Number(integer as f64));
                                },
                                RawBsonRef::Int64(integer)=>{
                                    new_map.insert(key.to_string(), Dynamic::Number(integer as f64));
                                },
                                RawBsonRef::String(string)=>{
                                    new_map.insert(key.to_string(), Dynamic::String(string.to_string()));
                                },
                                RawBsonRef::Boolean(boolean)=>{
                                    new_map.insert(key.to_string(), Dynamic::Boolean(boolean));
                                },
                                RawBsonRef::Array(list)=>{
                                    let mut new_list:Vec<Dynamic> = Vec::new();
                                    for array_item in list{
                                        match array_item {
                                            Err(_)=>{
                                                //Do nothing
                                            },
                                            Ok(list_value)=>{
                                                match list_value {
                                                    RawBsonRef::Double(double)=>{
                                                        new_list.push(Dynamic::Number(double));
                                                    },
                                                    RawBsonRef::Int32(integer)=>{
                                                        new_list.push(Dynamic::Number(integer as f64));
                                                    },
                                                    RawBsonRef::Int64(integer)=>{
                                                        new_list.push(Dynamic::Number(integer as f64));
                                                    },
                                                    RawBsonRef::String(string)=>{
                                                        new_list.push(Dynamic::String(string.to_string()));
                                                    },
                                                    RawBsonRef::Boolean(boolean)=>{
                                                        new_list.push(Dynamic::Boolean(boolean));
                                                    },
                                                    _ => (),
                                                }
                                            },
                                        }
                                    }
                                    new_map.insert(key.to_string(), Dynamic::List(new_list));
                                },
                                _ => (),
                            }
                        },
                    }
                }
                return Ok(Map{
                    object: new_map,
                });
            },
        }
    }
    pub fn save_as_bytes(&self) -> Result<Vec<u8>, EasyBsonError> {
        // Recursive nested conversion function scoped entirely inside save_as_bytes
        fn to_bson(value: &Dynamic) -> Bson {
            match value {
                Dynamic::Number(n) => Bson::Double(*n),
                Dynamic::Boolean(b) => Bson::Boolean(*b),
                Dynamic::String(s) => Bson::String(s.clone()),
                Dynamic::List(list) => {
                    let mut bson_arr = Vec::new();
                    for item in list {
                        bson_arr.push(to_bson(item));
                    }
                    Bson::Array(bson_arr)
                }
                Dynamic::Null => Bson::Null,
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let mut map:Map = Map { 
            object: HashMap::new(),
        };
        map.insert("message".to_string(), Dynamic::String("Hello World".to_string()));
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
                    },
                }
            }
        }
    }
}

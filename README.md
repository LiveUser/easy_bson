# Easy BSON
A BSON library wrapper to attempt to simplify working with BSON format.\
Hecho en Puerto Rico por Radamés Jomuel Valentín Reyes

## Note:
Now supports:
- Integer (signed)
- UnsignedInteger
- Float
- Boolean
- String
- Map (and nested maps)
- List

## Classes

### Map
This is the core of the library. Everything is stored as a Map. All functions are within the map.

#### Properties
- object
Do not touch. Use the functions to interact instead.

#### Functions
- new
Returns a new Map
- insert
Inserts the desired key/value pair
- remove
Removes the desired key/value pair
- get
Returns a dynamic enum with the value asociated with the key
- load_from_bytes
Returns a Map from the loaded BSON bytes
- save_as_bytes
Returns BSON bytes for the current Map

### EasyBsonError

#### Properties
- message
An error message

## Enums

### Dynamic

#### Enum Values
- Integer
Signed integer. Stored as a BSON Int64.
- UnsignedInteger
Unsigned integer. Stored as a BSON Int64 when it fits; otherwise falls back to a BSON Double.
- Float
Floating point number. Stored as a BSON Double.
- Boolean
- String
- Map
- List
- Null

## Full example
~~~rs
let mut map:Map = Map { 
    object: HashMap::new(),
};
let mut nested_map:Map = Map {
    object: HashMap::new(),
};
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
~~~
# Easy BSON
A BSON library wrapper to attempt to simplify working with BSON format.
## Note:
Not all data types are supported
## Classes
### Map
This is the core of the library. Everything is stored as a Map. All functions are within the map.
#### Properties
- object
Do not touch. Use the functions to interact instead.
#### Functions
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
- Number
- Boolean
- String
- List
- Null
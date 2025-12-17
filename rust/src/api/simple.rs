

use std::collections::HashMap;

use crate::api::normalizer_byte::{get_string_encoding, get_string_from_bytes};

#[flutter_rust_bridge::frb(sync)] // Synchronous mode for simplicity of the demo
pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    // Default utilities - feel free to customize
    flutter_rust_bridge::setup_default_user_utils();
}

#[flutter_rust_bridge::frb]
pub fn detect_bytes_encoding(bytes: Vec<u8> ) ->Result<String,String> {
    get_string_encoding(&bytes)
}


#[flutter_rust_bridge::frb]
pub fn auto_decode_from_bytes(bytes: Vec<u8>) ->Result<HashMap<String,String>,String> {
    get_string_from_bytes(&bytes)
}





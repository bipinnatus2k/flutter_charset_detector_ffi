use std::collections::HashMap;

use charset_normalizer_rs;

pub  fn get_string_encoding(bytes: &[u8]) ->Result<String,String> {
    let result   = charset_normalizer_rs::from_bytes(bytes, None)?;
    if let Some(best_match) = result.get_best() {
        Ok(best_match.encoding().to_string())
    } else {
        Err("Unknown Charset".to_string())
    }
}


pub fn get_string_from_bytes(bytes: &[u8]) ->Result<HashMap<String,String>,String> {
    let result   = charset_normalizer_rs::from_bytes(bytes, None)?;
    if let Some(best_match) = result.get_best() {
        let encoding  = best_match.encoding();
        let content    = best_match.decoded_payload();
        Ok(HashMap::from([
            ("charset".to_string(), encoding.to_string()),
            ("string".to_string(), content.expect("Can't decoding").to_string())
        ]))
    } else {
        Err("Unknown Charset ".to_string())
    }
}

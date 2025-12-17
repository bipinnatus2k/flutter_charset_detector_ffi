use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        let name = "World".to_string();
        let result = greet(name);
        assert_eq!(result, "Hello, World!");
    }

    #[test]
    fn test_greet_empty_name() {
        let name = "".to_string();
        let result = greet(name);
        assert_eq!(result, "Hello, !");
    }

    #[test]
    fn test_detect_bytes_encoding_utf8() {
        let bytes = "Hello, 世界!".as_bytes().to_vec();
        let result = detect_bytes_encoding(bytes).unwrap();
        assert_eq!(result, "utf-8");
    }

    #[test]
    fn test_detect_bytes_encoding_ascii() {
        let bytes = b"Hello, World!".to_vec();
        let result = detect_bytes_encoding(bytes).unwrap();
        assert!(result == "ascii" || result == "windows-1252");
    }

    #[test]
    fn test_auto_decode_from_bytes_utf8() {
        let bytes = "测试文本".as_bytes().to_vec();
        let result = auto_decode_from_bytes(bytes).unwrap();
        assert_eq!(result.get("charset").unwrap(), "utf-8");
        assert_eq!(result.get("string").unwrap(), "测试文本");
    }

    #[test]
    fn test_detect_bytes_encoding_empty() {
        let bytes = vec![];
        let result = detect_bytes_encoding(bytes);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unknown Charset");
    }

    #[test]
    fn test_auto_decode_from_bytes_large_text() {
        let large_text = "A".repeat(1000);
        let bytes = large_text.as_bytes().to_vec();
        let result = auto_decode_from_bytes(bytes).unwrap();
        assert!(!result.get("charset").unwrap().is_empty());
        assert_eq!(result.get("string").unwrap().len(), 1000);
    }
}
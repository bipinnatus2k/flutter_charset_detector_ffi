import 'dart:typed_data';

import 'package:flutter_charset_detector_ffi/src/rust/api/simple.dart';
import 'package:flutter_charset_detector_platform_interface/decoding_result.dart';
import 'package:flutter_charset_detector_platform_interface/flutter_charset_detector_platform_interface.dart';

class NativeFlutterCharsetDetector extends CharsetDetectorPlatform {
  @override
  Future<String> detect(Uint8List bytes) {
    return detectBytesEncoding(bytes: bytes);
  }

  @override
  Future<DecodingResult> autoDecode(Uint8List bytes) {
    return autoDecodeFromBytes(bytes: bytes)
        .then((bytes) => DecodingResult.fromJson(bytes));
  }
}

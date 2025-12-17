import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_charset_detector_ffi/flutter_charset_detector_ffi.dart';

void main() {
  group('API Function Tests', () {
    test('greet function signature', () {
      // 编译时检查函数签名
      expect(greet, isA<Function>());
    });

    test('detectBytesEncoding function signature', () {
      expect(detectBytesEncoding, isA<Function>());
    });

    test('autoDecodeFromBytes function signature', () {
      expect(autoDecodeFromBytes, isA<Function>());
    });

    test('function availability', () {
      // 这些测试验证函数在编译时是可用的
      // 实际的FFI函数调用在单元测试环境中可能失败
      expect(greet, isNotNull);
      expect(detectBytesEncoding, isNotNull);
      expect(autoDecodeFromBytes, isNotNull);
    });
  });
}

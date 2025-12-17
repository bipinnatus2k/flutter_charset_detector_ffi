import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_charset_detector_ffi/flutter_charset_detector_ffi.dart';

void main() {
  group('Flutter Charset Detector FFI API Validation', () {
    // 这些测试验证API函数在编译时的可用性
    // 他们不尝试调用FFI函数，以防在单元测试环境中失败

    test('Greet function signature validation', () {
      expect(greet, isA<Function>());
    });

    test('Detect bytes encoding function signature validation', () {
      expect(detectBytesEncoding, isA<Function>());
    });

    test('Auto decode from bytes function signature validation', () {
      expect(autoDecodeFromBytes, isA<Function>());
    });

    test('Function existence checks', () {
      // 验证导出的函数不为空
      expect(greet, isNotNull);
      expect(detectBytesEncoding, isNotNull);
      expect(autoDecodeFromBytes, isNotNull);
    });

    test('API function parameters validation', () {
      // 通过编译时类型检查来验证参数类型
      final greetFunction = greet;
      final detectFunction = detectBytesEncoding;
      final autoDecodeFunction = autoDecodeFromBytes;

      // 这些检查确保函数在代码完成和其他编译时工具中可见
      expect(greetFunction, isA<dynamic Function({required String name})>());
      expect(detectFunction,
          isA<Future<dynamic> Function({required List<int> bytes})>());
      expect(autoDecodeFunction,
          isA<Future<dynamic> Function({required List<int> bytes})>());
    });
  });
}

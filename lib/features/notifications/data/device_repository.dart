import 'package:dio/dio.dart';

import '../../../core/network/api_client.dart';

/// Talks to `POST/DELETE /me/devices`: which phones should receive this
/// account's push notifications.
class DeviceRepository {
  DeviceRepository(this._dio);

  final Dio _dio;

  Future<void> register({required String token, required String platform}) async {
    try {
      await _dio.post('/me/devices', data: {'token': token, 'platform': platform});
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<void> unregister(String token) async {
    try {
      await _dio.delete('/me/devices', data: {'token': token});
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }
}

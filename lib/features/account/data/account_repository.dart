import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/api_client.dart';
import '../../../core/network/network_providers.dart';

final accountRepositoryProvider = Provider<AccountRepository>(
  (ref) => AccountRepository(ref.watch(apiClientProvider)),
);

/// Talks to the backend's `account` feature (MVP-06): password recovery,
/// email verification, terms, and deleting the account.
class AccountRepository {
  AccountRepository(this._dio);

  final Dio _dio;

  Future<T> _call<T>(Future<T> Function() request) async {
    try {
      return await request();
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  /// Always succeeds for a well-formed request, account or not: the
  /// backend does not tell who is registered.
  Future<void> forgotPassword(String email) =>
      _call(() => _dio.post('/auth/password/forgot', data: {'email': email.trim()}));

  Future<void> resetPassword({required String email, required String code, required String newPassword}) =>
      _call(() => _dio.post('/auth/password/reset', data: {
            'email': email.trim(),
            'code': code.trim(),
            'new_password': newPassword,
          }));

  Future<void> requestEmailVerification() => _call(() => _dio.post('/me/email/verification'));

  Future<void> verifyEmail(String code) => _call(() => _dio.post('/me/email/verify', data: {'code': code.trim()}));

  Future<void> acceptTerms() => _call(() => _dio.post('/me/terms'));

  /// [confirmation] must be `ELIMINAR`.
  Future<void> deleteAccount(String confirmation) =>
      _call(() => _dio.delete('/me', data: {'confirmation': confirmation.trim()}));
}

/// Uniform error shape for every backend call, built from the `{"error":
/// "..."}` body the Rust API returns on non-2xx responses (see
/// `backend/src/shared/error.rs`).
class ApiException implements Exception {
  const ApiException({required this.message, this.statusCode, this.code});

  final String message;
  final int? statusCode;

  /// A machine-readable reason, when the backend sends one.
  final String? code;

  bool get isUnauthorized => statusCode == 401;

  /// The account was suspended by Cerca (MVP-13). The session is over,
  /// and [message] says why.
  bool get isSuspended => statusCode == 403 && code == 'account_suspended';
  bool get isNotFound => statusCode == 404;

  /// `/auth/google` answering "I need to know whether this person is a
  /// client or a technician before I can create the account". The app
  /// asks and retries rather than showing this as a failure.
  bool get isRoleRequired => statusCode == 422;

  @override
  String toString() => message;
}

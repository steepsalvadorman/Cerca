import 'package:freezed_annotation/freezed_annotation.dart';

part 'auth_user.freezed.dart';
part 'auth_user.g.dart';

/// Mirrors the backend's `UserResponse` (see
/// `backend/src/features/auth/interfaces/http/dto.rs`).
@freezed
abstract class AuthUser with _$AuthUser {
  const factory AuthUser({
    required String id,
    required String email,
    required String name,
    required String role, // "client" | "technician"
    required DateTime createdAt,
    /// From `GET /me` only; `null` in a sign-in response, which does not
    /// read the account's status.
    bool? emailVerified,
    /// True when the account has not accepted the current terms (created
    /// before they existed). The app asks before going on (MVP-06).
    bool? needsTerms,
  }) = _AuthUser;

  factory AuthUser.fromJson(Map<String, dynamic> json) => _$AuthUserFromJson(json);
}

extension AuthUserRole on AuthUser {
  bool get isTechnician => role == 'technician';
  bool get isClient => role == 'client';
}

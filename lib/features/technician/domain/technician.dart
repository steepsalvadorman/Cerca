import 'package:freezed_annotation/freezed_annotation.dart';

part 'technician.freezed.dart';
part 'technician.g.dart';

/// Mirrors the backend's `TechnicianResponse` (see
/// `backend/src/features/technician/interfaces/http/dto.rs`).
@freezed
abstract class Technician with _$Technician {
  const factory Technician({
    required int id,
    required String name,
    required String mono,
    required String oficio,
    required double rating,
    required int reviews,
    required String priceLabel,
    required int coverageKm,
    required List<String> availableDays,
    required List<String> categories,
    /// District slugs the technician covers (`CercaSeedData.districts`).
    /// Replaces the old `distance`/`pin_top`/`pin_left`, which were
    /// placeholders shown as if real (docs/qa/vacios-mvp.md, MVP-02).
    @Default(<String>[]) List<String> districts,
    /// `+51` and nine digits. Only in the technician's own profile
    /// (`GET /technician/profile`); `/providers` never carries it.
    String? phone,
    required bool isVerified,
    /// Fewer reviews than make an average meaningful (MVP-14).
    @Default(false) bool isNew,
    /// Jobs this technician withdrew from after accepting (MVP-09).
    @Default(0) int withdrawals,
  }) = _Technician;

  factory Technician.fromJson(Map<String, dynamic> json) => _$TechnicianFromJson(json);
}

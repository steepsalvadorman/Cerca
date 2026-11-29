import 'package:freezed_annotation/freezed_annotation.dart';

part 'cerca_state.freezed.dart';

enum SortBy { price, rating }

@freezed
abstract class CercaState with _$CercaState {
  const factory CercaState({
    @Default({'gasfiteria', 'electrodomesticos'}) Set<String> techCategories,
    @Default(8) int coverageKm,
    @Default(<String>{}) Set<String> techDistricts,
    @Default({'lun', 'mar', 'mie', 'jue', 'vie'}) Set<String> availableDays,
    @Default(SortBy.price) SortBy sortBy,
    @Default(0) int rating,
    @Default(1) int selectedTechId,
  }) = _CercaState;
}

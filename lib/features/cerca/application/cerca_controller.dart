import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../../auth/application/auth_controller.dart';
import 'cerca_state.dart';

part 'cerca_controller.g.dart';

/// UI selections shared across screens: which technician the client is
/// looking at, how offers are sorted, the rating being drafted, and the
/// technician's profile form.
///
/// This used to mirror the whole prototype state, including a fake
/// payment, a fee schedule, project teams and document statuses that
/// started out as "uploaded". None of it reached the backend; the real
/// values now come from the API (docs/qa/vacios-mvp.md, MVP-20).
///
/// Kept alive across navigation, so it must also be reset on sign-out.
@Riverpod(keepAlive: true)
class CercaController extends _$CercaController {
  @override
  CercaState build() {
    // Without this, the next account would inherit the previous one's
    // trade categories, coverage radius and drafted rating.
    ref.listen(authControllerProvider, (_, next) {
      if (next.value == null) state = const CercaState();
    });
    return const CercaState();
  }

  void selectTech(int id) => state = state.copyWith(selectedTechId: id);

  void setSort(SortBy sort) => state = state.copyWith(sortBy: sort);

  void setRating(int n) => state = state.copyWith(rating: n);

  void toggleTechCategory(String id) {
    final next = {...state.techCategories};
    if (!next.remove(id)) next.add(id);
    state = state.copyWith(techCategories: next);
  }

  void setCoverageKm(int km) => state = state.copyWith(coverageKm: km);

  void setTechDistricts(Set<String> districts) => state = state.copyWith(techDistricts: {...districts});

  void toggleDay(String day) {
    final next = {...state.availableDays};
    if (!next.remove(day)) next.add(day);
    state = state.copyWith(availableDays: next);
  }
}

import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

import 'package:cerca/features/cerca/application/cerca_seed_data.dart';
import 'package:cerca/features/client/domain/client_address.dart';
import 'package:cerca/features/job_request/domain/job_request.dart';
import 'package:cerca/features/technician/domain/technician.dart';

/// Week 2 of the MVP plan (docs/qa/vacios-mvp.md, MVP-02/03): jobs,
/// technicians and addresses carry a district, and the app's catalog
/// must be the backend's.
void main() {
  group('district catalog', () {
    /// The backend refuses any slug outside `DISTRICTS`, with a 422 that
    /// would only show up when someone picks the odd district. Reading
    /// the Rust source keeps the two lists from drifting apart.
    test('matches the backend catalog exactly', () {
      final source = File('backend/src/shared/catalog.rs').readAsStringSync();
      final block = source.substring(source.indexOf('pub const DISTRICTS'));
      final body = block.substring(block.indexOf('['), block.indexOf('];'));
      final backend = RegExp(r'"([a-z_]+)"').allMatches(body).map((m) => m.group(1)!).toSet();

      final app = CercaSeedData.districts.map((d) => d.id).toSet();

      expect(backend, hasLength(50));
      expect(app, backend);
    });

    test('trades match the backend catalog too', () {
      final source = File('backend/src/shared/catalog.rs').readAsStringSync();
      final block = source.substring(source.indexOf('pub const TRADE_CATEGORIES'));
      final body = block.substring(block.indexOf('['), block.indexOf('];'));
      final backend = RegExp(r'"([a-z_]+)"').allMatches(body).map((m) => m.group(1)!).toSet();

      // The app shows a subset of trades; every one it offers must exist.
      for (final category in CercaSeedData.categories) {
        expect(backend, contains(category.id));
      }
    });

    test('is sorted by name, ignoring accents', () {
      final labels = CercaSeedData.districts.map((d) => CercaSeedData.fold(d.label)).toList();
      expect(labels, [...labels]..sort());
    });

    test('labels a slug, and shows an unknown one as is', () {
      expect(CercaSeedData.districtLabel('jesus_maria'), 'Jesús María');
      expect(CercaSeedData.districtLabel('lima'), 'Cercado de Lima');
      expect(CercaSeedData.districtLabel(null), isNull);
      expect(CercaSeedData.districtLabel('narnia'), 'narnia');
    });
  });

  group('district from a geocoded place', () {
    test('ignores accents, case and spacing', () {
      expect(CercaSeedData.districtIdForPlace('Miraflores'), 'miraflores');
      expect(CercaSeedData.districtIdForPlace('jesus maria'), 'jesus_maria');
      expect(CercaSeedData.districtIdForPlace('  San   Martín de Porres '), 'san_martin_de_porres');
      expect(CercaSeedData.districtIdForPlace('Distrito de Breña'), 'brena');
    });

    test('knows the names people actually use', () {
      expect(CercaSeedData.districtIdForPlace('Surco'), 'santiago_de_surco');
      expect(CercaSeedData.districtIdForPlace('Lurigancho-Chosica'), 'lurigancho');
      expect(CercaSeedData.districtIdForPlace('Carmen de la Legua Reynoso'), 'carmen_de_la_legua_reynoso');
    });

    test('says nothing rather than guessing', () {
      expect(CercaSeedData.districtIdForPlace(null), isNull);
      expect(CercaSeedData.districtIdForPlace(''), isNull);
      expect(CercaSeedData.districtIdForPlace('Arequipa'), isNull);
    });
  });

  group('parsing', () {
    test('a technician carries districts and no invented distance', () {
      final technician = Technician.fromJson({
        'id': 1,
        'name': 'Marcelo Ríos',
        'mono': 'MR',
        'oficio': 'Gasfitero',
        'rating': 4.9,
        'reviews': 12,
        'price_label': 'Desde S/ 60',
        'coverage_km': 10,
        'available_days': ['lun'],
        'categories': ['gasfiteria'],
        'districts': ['miraflores', 'barranco'],
        'is_verified': true,
      });

      expect(technician.districts, ['miraflores', 'barranco']);
    });

    test('a technician from an older backend without districts still parses', () {
      final technician = Technician.fromJson({
        'id': 1,
        'name': 'Ana',
        'mono': 'AN',
        'oficio': 'Electricista',
        'rating': 5.0,
        'reviews': 0,
        'price_label': 'A convenir',
        'coverage_km': 5,
        'available_days': <String>[],
        'categories': <String>[],
        'is_verified': true,
      });

      expect(technician.districts, isEmpty);
    });

    test('an open auction shows its trade and district', () {
      final job = JobRequest.fromJson({
        'id': '709f7240-bb97-4efe-9da5-b70039805d24',
        'job_kind': 'bidding',
        'status': 'pending',
        'title': 'Gasfitería: fuga',
        'category': 'gasfiteria',
        'district': 'san_isidro',
        'created_at': '2026-11-29T10:00:00+00:00',
      });

      expect(job.category, 'gasfiteria');
      expect(job.district, 'san_isidro');
      expect(job.address, isNull);
    });

    test('an address may come without a district', () {
      final old = ClientAddress.fromJson({'id': 'a', 'label': 'Casa', 'detail': 'Av. Larco 1'});
      final current = ClientAddress.fromJson({
        'id': 'b',
        'label': 'Oficina',
        'detail': 'Av. Javier Prado 450',
        'district': 'san_isidro',
      });

      expect(old.district, isNull);
      expect(current.district, 'san_isidro');
    });
  });
}

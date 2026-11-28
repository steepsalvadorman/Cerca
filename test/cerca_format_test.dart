import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

import 'package:cerca/features/cerca/application/cerca_format.dart';
import 'package:cerca/features/cerca/application/cerca_seed_data.dart';

/// `formatSoles` is pure and had no test at all, which is how the CLP/S
/// mix-up in the seed data survived (GAP-95): money formatting and money
/// literals were both unverified.
void main() {
  group('formatSoles', () {
    test('groups thousands the es-PE way', () {
      expect(formatSoles(1234), 'S/ 1,234.00');
      expect(formatSoles(999), 'S/ 999.00');
      expect(formatSoles(1000), 'S/ 1,000.00');
      expect(formatSoles(1000000), 'S/ 1,000,000.00');
    });

    test('handles zero and single digits', () {
      expect(formatSoles(0), 'S/ 0.00');
      expect(formatSoles(7), 'S/ 7.00');
    });

    test('puts the sign before the digits, after the symbol', () {
      expect(formatSoles(-5), 'S/ -5.00');
      expect(formatSoles(-1234), 'S/ -1,234.00');
    });

    test('does not overflow on the largest amount the backend can send', () {
      // The backend stores fee/price/agreed_price as i32.
      expect(formatSoles(2147483647), 'S/ 2,147,483,647.00');
    });
  });

  group('formatShortDate', () {
    test('renders a short local date', () {
      expect(formatShortDate('2026-07-02T12:00:00Z'), contains('jul'));
    });

    test('throws on an unparseable timestamp', () {
      // Documented as-is: unlike formatSoles this one is not defensive, and
      // `client_account_screen.dart` calls it straight on server data. The
      // fix belongs with GAP-50; this test pins today's behaviour so a
      // change is deliberate.
      expect(() => formatShortDate('not-a-date'), throwsA(isA<FormatException>()));
    });
  });

  /// The regression test for GAP-95 and MVP-20.
  ///
  /// The seed once carried the prototype's Chilean-peso prices, and later
  /// demo technicians, teams and offers that screens fell back to as if
  /// they were real. People and money now come only from the API, so the
  /// catalog must not grow them back.
  group('the fixed catalog holds no people and no money', () {
    // Code only: the doc comment explains what used to live here.
    final source = File('lib/features/cerca/application/cerca_seed_data.dart')
        .readAsLinesSync()
        .where((line) => !line.trimLeft().startsWith('//'))
        .join('\n');

    test('no money literal', () {
      expect(source, isNot(matches(RegExp(r'S/ ?\d|\$ ?\d'))));
      expect(source, isNot(contains('price')));
      expect(source, isNot(contains('Cost')));
    });

    test('no demo providers or offers', () {
      for (final word in ['Technician(', 'TechTeam(', 'JobOffer(', 'rating:']) {
        expect(source, isNot(contains(word)), reason: word);
      }
    });

    test('offers only trades the backend accepts', () {
      const backendTrades = {
        'gasfiteria', 'electricidad', 'carpinteria', 'pintura', 'cerrajeria',
        'electrodomesticos', 'jardineria', 'climatizacion',
        'piscinas', 'pozos', 'tarrajeo', 'construccion',
      };
      for (final category in CercaSeedData.categories) {
        expect(backendTrades, contains(category.id));
      }
    });
  });

  /// The regression test for GAP-96: progress must count the mandatory
  /// documents only. The backend verifies a technician on three of them
  /// (`MANDATORY_DOCUMENT_KEYS`), so dividing by the full list left anyone
  /// who had uploaded everything required reading "3 de 4" forever.
  group('document requirements', () {
    test('the optional document is excluded from the mandatory list', () {
      expect(CercaSeedData.docRequirements.length, 4);
      expect(CercaSeedData.mandatoryDocRequirements.length, 3);

      final keys = CercaSeedData.mandatoryDocRequirements.map((d) => d.key).toList();
      expect(keys, containsAll(<String>['cedula', 'antecedentes', 'especialidad']));
      expect(
        keys,
        isNot(contains('seguro')),
        reason: 'seguro is optional and must not gate verification',
      );
    });

    test('every mandatory document appears in the full list', () {
      final allKeys = CercaSeedData.docRequirements.map((d) => d.key).toSet();
      for (final requirement in CercaSeedData.mandatoryDocRequirements) {
        expect(allKeys, contains(requirement.key));
      }
    });
  });
}

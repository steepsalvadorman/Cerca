import 'dart:io';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:cerca/core/router/route_paths.dart';
import 'package:cerca/features/job_request/domain/job_request.dart';
import 'package:cerca/features/notifications/application/push_config.dart';
import 'package:cerca/features/notifications/application/push_controller.dart';
import 'package:cerca/features/technician/domain/technician.dart';

/// Week 3 of the MVP plan (docs/qa/vacios-mvp.md, MVP-01 and decision 11).
void main() {
  group('notification routes', () {
    /// The backend names each event in `PushEvent::kind`. A kind the app
    /// does not route opens nothing when tapped, which looks broken.
    test('every kind the backend sends opens a screen', () {
      final source = File('backend/src/features/notifications/domain/push.rs').readAsStringSync();
      final body = source.substring(source.indexOf('pub fn kind(&self)'));
      final kinds = RegExp(r'=> "([a-z_]+)"').allMatches(body.substring(0, body.indexOf('\n    }\n'))).map((m) => m.group(1)!).toSet();

      expect(kinds, hasLength(13));
      for (final kind in kinds) {
        expect(routeForNotification(kind, 'job-1'), isNotNull, reason: kind);
      }
    });

    test('each one goes where its reader acts on it', () {
      expect(routeForNotification('direct_request', 'j'), RoutePaths.technicianJobDetail);
      expect(routeForNotification('offer_chosen', 'j'), RoutePaths.technicianJobDetail);
      expect(routeForNotification('job_cancelled', 'j'), RoutePaths.technicianJobDetail);
      expect(routeForNotification('direct_accepted', 'j'), RoutePaths.tracking);
      expect(routeForNotification('direct_declined', 'j'), RoutePaths.tracking);
      expect(routeForNotification('offer_received', 'j'), RoutePaths.jobBidding);
      expect(routeForNotification('new_message', 'abc-123'), RoutePaths.chatFor('abc-123'));
    });

    test('an unknown kind from a newer backend opens nothing', () {
      expect(routeForNotification('something_new', 'j'), isNull);
      expect(routeForNotification(null, 'j'), isNull);
    });
  });

  group('without Firebase settings', () {
    test('push is off and nothing touches Firebase', () async {
      expect(PushConfig.fromEnvironment(), isNull);
      expect(await PushConfig.initialize(), isFalse);

      final container = ProviderContainer();
      addTearDown(container.dispose);
      expect(container.read(pushEnabledProvider), isFalse);
      // Would throw if it reached for FirebaseMessaging.
      await container.read(pushControllerProvider).signOut(canCallApi: true);
    });
  });

  group('the technician phone', () {
    test('comes with the own profile and is optional elsewhere', () {
      Map<String, dynamic> profile({String? phone}) => {
            'id': 1,
            'name': 'Marcelo',
            'mono': 'MA',
            'oficio': 'Gasfitero',
            'rating': 4.9,
            'reviews': 3,
            'price_label': 'Desde S/ 60',
            'coverage_km': 5,
            'available_days': ['lun'],
            'categories': ['gasfiteria'],
            'districts': ['miraflores'],
            'is_verified': true,
            'phone': ?phone,
          };

      expect(Technician.fromJson(profile(phone: '+51987654321')).phone, '+51987654321');
      expect(Technician.fromJson(profile()).phone, isNull);
    });

    test('reaches the client on an active job', () {
      final job = JobRequest.fromJson({
        'id': 'j',
        'job_kind': 'direct',
        'status': 'active',
        'technician_phone': '+51987654321',
        'created_at': '2026-11-29T10:00:00+00:00',
      });
      expect(job.technicianPhone, '+51987654321');
    });
  });
}

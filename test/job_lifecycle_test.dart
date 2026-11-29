import 'package:flutter_test/flutter_test.dart';

import 'package:cerca/core/router/route_paths.dart';
import 'package:cerca/features/job_request/domain/job_offer.dart';
import 'package:cerca/features/job_request/domain/job_request.dart';
import 'package:cerca/features/notifications/application/push_controller.dart';
import 'package:cerca/features/technician/domain/technician.dart';

/// Week 4 of the MVP plan (docs/qa/vacios-mvp.md, MVP-09, 11, 12 and 14).
void main() {
  test('a job carries its arrival estimate and why it ended', () {
    final job = JobRequest.fromJson({
      'id': 'j',
      'job_kind': 'direct',
      'status': 'cancelled',
      'agreed_price': 120,
      'agreed_eta': 'Hoy 4 pm',
      'cancellation_reason': 'El técnico se retiró: se me malogró la moto',
      'created_at': '2026-11-29T10:00:00+00:00',
    });

    expect(job.agreedPrice, 120);
    expect(job.agreedEta, 'Hoy 4 pm');
    expect(job.cancellationReason, startsWith('El técnico se retiró'));
  });

  test('a technician says whether they are new and how often they left', () {
    final technician = Technician.fromJson({
      'id': 1,
      'name': 'Ana',
      'mono': 'AN',
      'oficio': 'Electricista',
      'rating': 5.0,
      'reviews': 1,
      'price_label': 'Desde S/ 70',
      'coverage_km': 5,
      'available_days': ['lun'],
      'categories': ['electricidad'],
      'is_verified': true,
      'is_new': true,
      'withdrawals': 2,
    });

    expect(technician.isNew, isTrue);
    expect(technician.withdrawals, 2);
  });

  test('an older backend without the new fields still parses', () {
    final offer = JobOffer.fromJson({
      'id': 1,
      'job_request_id': 'j',
      'technician_profile_id': 3,
      'price': 90,
      'eta': 'Mañana',
      'name': 'Jorge',
      'mono': 'JO',
      'oficio': 'Carpintero',
      'rating': 4.7,
      'verified': true,
    });

    expect(offer.isNew, isFalse);
    expect(offer.reviews, 0);
  });

  test('lifecycle notifications open the screen their reader acts on', () {
    expect(routeForNotification('withdrew_reopened', 'j'), RoutePaths.jobBidding, reason: 'pick another offer');
    expect(routeForNotification('withdrew_cancelled', 'j'), RoutePaths.tracking);
    expect(routeForNotification('auction_expired', 'j'), RoutePaths.tracking);
    expect(routeForNotification('direct_expired', 'j'), RoutePaths.tracking);
    expect(routeForNotification('stale_expired', 'j'), RoutePaths.tracking);
    expect(routeForNotification('stale_warning', 'j'), RoutePaths.technicianJobDetail, reason: 'the technician updates it');
  });
}

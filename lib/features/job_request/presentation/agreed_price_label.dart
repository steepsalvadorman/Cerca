import '../../cerca/application/cerca_format.dart';
import '../domain/job_request.dart';

/// Human-readable "what was agreed" label for a job, shown on the tracking
/// and rating screens. Only bidding jobs record a single agreed price (the
/// chosen offer's); direct jobs are negotiated with the technician outside
/// the app. Project jobs are retired (docs/qa/vacios-mvp.md, MVP-04), and
/// the old ones the backend still returns were all cancelled.
String agreedPriceLabel(JobRequest? job) {
  if (job == null) return 'Por confirmar';
  switch (job.jobKind) {
    case 'bidding':
      return job.agreedPrice != null ? formatSoles(job.agreedPrice!) : 'Por confirmar';
    case 'direct':
      return 'Directo con el técnico';
    default:
      return 'Por confirmar';
  }
}

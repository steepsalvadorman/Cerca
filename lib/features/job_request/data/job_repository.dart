import 'package:dio/dio.dart';

import '../../../core/network/api_client.dart';
import '../domain/job_offer.dart';
import '../domain/job_request.dart';

class PayFeeResult {
  const PayFeeResult({required this.simulated, required this.gatewayReference});

  final bool simulated;
  final String gatewayReference;
}

class TechnicianJobsBundle {
  const TechnicianJobsBundle({required this.assigned, required this.openForBid});

  final List<JobRequest> assigned;
  final List<JobRequest> openForBid;
}

/// Talks to the `job` feature of the backend (`/jobs`, `/jobs/{id}/...`,
/// `/client/history`, `/technician/jobs`).
class JobRepository {
  JobRepository(this._dio);

  final Dio _dio;

  Future<JobRequest> createJob({
    int? technicianProfileId,
    int? techTeamId,
    required String jobKind,
    String? title,
    String? address,
    required String category,
    required String district,
    bool? mobilityIncluded,
  }) async {
    try {
      final response = await _dio.post('/jobs', data: {
        'technician_profile_id': technicianProfileId,
        'tech_team_id': techTeamId,
        'job_kind': jobKind,
        'title': title,
        'address': address,
        'category': category,
        'district': district,
        'mobility_included': mobilityIncluded,
      });
      return JobRequest.fromJson(response.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<JobRequest> getJob(String jobId) async {
    try {
      final response = await _dio.get('/jobs/$jobId');
      return JobRequest.fromJson(response.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<PayFeeResult> payFee(String jobId, String paymentMethod) async {
    try {
      final response = await _dio.post('/jobs/$jobId/pay', data: {'payment_method': paymentMethod});
      final data = response.data as Map<String, dynamic>;
      return PayFeeResult(
        simulated: data['simulated'] as bool? ?? false,
        gatewayReference: data['gateway_reference'] as String? ?? '',
      );
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<void> advance(String jobId) async {
    try {
      await _dio.post('/jobs/$jobId/advance');
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<void> rate(String jobId, int rating, {String? comment}) async {
    try {
      await _dio.post('/jobs/$jobId/rate', data: {'rating': rating, 'comment': comment});
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<List<JobOffer>> getOffers(String jobId) async {
    try {
      final response = await _dio.get('/jobs/$jobId/offers');
      return (response.data as List).map((e) => JobOffer.fromJson(e as Map<String, dynamic>)).toList();
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  /// The named technician accepts a direct hire (costs one credit),
  /// naming the price and when they can go, as an offer does (MVP-12).
  Future<void> acceptDirect(String jobId, {required int price, required String eta}) async {
    try {
      await _dio.post('/jobs/$jobId/accept', data: {'price': price, 'eta': eta});
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  /// The named technician turns down a direct hire (free).
  Future<void> declineDirect(String jobId) async {
    try {
      await _dio.post('/jobs/$jobId/decline');
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  /// The assigned technician leaves the job (MVP-09). Returns true when an
  /// auction went back to the client's other offers, false when a direct
  /// hire ended.
  Future<bool> withdraw(String jobId, {required String reason}) async {
    try {
      final response = await _dio.post('/jobs/$jobId/withdraw', data: {'reason': reason});
      return (response.data as Map<String, dynamic>)['outcome'] == 'reopened';
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  /// "Reportar un problema" about the other person of the job (MVP-13).
  Future<void> reportProblem(String jobId, {required String reason, String detail = ''}) async {
    try {
      await _dio.post('/jobs/$jobId/reports', data: {
        'reason': reason,
        if (detail.isNotEmpty) 'detail': detail,
      });
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<void> chooseOffer(String jobId, int offerId) async {
    try {
      await _dio.post('/jobs/$jobId/offers/choose', data: {'offer_id': offerId});
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<void> submitOffer(String jobId, {required int price, required String eta}) async {
    try {
      await _dio.post('/jobs/$jobId/offers', data: {'price': price, 'eta': eta});
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<TechnicianJobsBundle> getTechnicianJobs() async {
    try {
      final response = await _dio.get('/technician/jobs');
      final data = response.data as Map<String, dynamic>;
      return TechnicianJobsBundle(
        assigned: (data['assigned'] as List).map((e) => JobRequest.fromJson(e as Map<String, dynamic>)).toList(),
        openForBid: (data['open_for_bid'] as List).map((e) => JobRequest.fromJson(e as Map<String, dynamic>)).toList(),
      );
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }

  Future<List<JobRequest>> getClientHistory() async {
    try {
      final response = await _dio.get('/client/history');
      return (response.data as List).map((e) => JobRequest.fromJson(e as Map<String, dynamic>)).toList();
    } on DioException catch (e) {
      throw apiExceptionOf(e);
    }
  }
}

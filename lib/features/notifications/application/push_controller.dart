import 'dart:async';

import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/network_providers.dart';
import '../../../core/router/app_router.dart';
import '../../../core/router/route_paths.dart';
import '../../auth/application/auth_controller.dart';
import '../../chat/application/chat_controller.dart';
import '../../job_request/application/active_job_controller.dart';
import '../../job_request/application/client_history_controller.dart';
import '../../job_request/application/job_session_controller.dart';
import '../../job_request/application/offers_controller.dart';
import '../../job_request/application/technician_jobs_controller.dart';
import '../data/device_repository.dart';

/// Whether Firebase started (see `PushConfig.initialize`). Overridden in
/// `main`; false everywhere else, tests included, so nothing here touches
/// Firebase unless it is really there.
final pushEnabledProvider = Provider<bool>((ref) => false);

final deviceRepositoryProvider = Provider<DeviceRepository>(
  (ref) => DeviceRepository(ref.watch(apiClientProvider)),
);

/// Lets code outside the widget tree (a notification arriving while the
/// app is open) show a SnackBar.
final scaffoldMessengerKey = GlobalKey<ScaffoldMessengerState>();

/// The screen a notification opens, by the `type` the backend puts in its
/// data (`PushEvent::kind` in `backend/src/features/notifications`).
/// `null` for a type this version of the app does not know.
String? routeForNotification(String? type, String jobId) => switch (type) {
      // For the technician.
      'direct_request' || 'offer_chosen' || 'job_cancelled' || 'stale_warning' => RoutePaths.technicianJobDetail,
      // For the client.
      'direct_accepted' ||
      'direct_declined' ||
      'withdrew_cancelled' ||
      'auction_expired' ||
      'direct_expired' ||
      'stale_expired' => RoutePaths.tracking,
      // An auction the technician left is back to its other offers.
      'offer_received' || 'withdrew_reopened' => RoutePaths.jobBidding,
      // Either side.
      'new_message' => RoutePaths.chatFor(jobId),
      _ => null,
    };

/// Kept alive for the whole app (watched by `CercaApp`).
final pushControllerProvider = Provider<PushController>((ref) {
  final controller = PushController(ref);
  controller.start();
  ref.onDispose(controller.dispose);
  return controller;
});

/// Connects Firebase Cloud Messaging to the session (docs/qa/vacios-mvp.md,
/// MVP-01): registers this phone when someone signs in, keeps the token
/// current, forgets it on sign-out, and turns a notification into the
/// screen it is about.
///
/// Uses the classic registration token (`getToken`, `onTokenRefresh`,
/// `deleteToken`), deprecated in firebase_messaging 17 in favour of
/// Firebase Installation IDs (`register`, `onRegistered`). On purpose:
/// sends to an Android FID were reported failing with `404 UNREGISTERED`
/// (flutterfire#19017), and the backend reads that answer as "app
/// uninstalled" and forgets the device. FCM's `token` field still accepts
/// both, so moving to FIDs later only changes this class.
class PushController {
  PushController(this._ref);

  final Ref _ref;
  final List<StreamSubscription<Object?>> _subscriptions = [];
  String? _registeredToken;

  /// A notification tapped before the session was restored (cold start).
  /// Opened as soon as someone is signed in.
  RemoteMessage? _pendingTap;

  bool get _enabled => _ref.read(pushEnabledProvider);
  bool get _signedIn => _ref.read(authControllerProvider).value != null;

  void start() {
    if (!_enabled) return;
    final messaging = FirebaseMessaging.instance;
    _subscriptions
      ..add(FirebaseMessaging.onMessage.listen(_onForeground))
      ..add(FirebaseMessaging.onMessageOpenedApp.listen(_open))
      // ignore: deprecated_member_use
      ..add(messaging.onTokenRefresh.listen((token) {
        if (_signedIn) _register(token);
      }));
    // The app was opened by tapping a notification while it was closed.
    messaging.getInitialMessage().then((message) {
      if (message != null) _open(message);
    });

    _ref.listen(authControllerProvider, (previous, next) {
      final wasSignedIn = previous?.value != null;
      if (next.value != null && !wasSignedIn) _onSignedIn();
    }, fireImmediately: true);
  }

  void dispose() {
    for (final subscription in _subscriptions) {
      subscription.cancel();
    }
  }

  Future<void> _onSignedIn() async {
    try {
      // Android 13+ asks the person here; earlier versions grant it.
      final settings = await FirebaseMessaging.instance.requestPermission();
      if (settings.authorizationStatus != AuthorizationStatus.denied) {
        // ignore: deprecated_member_use
        final token = await FirebaseMessaging.instance.getToken();
        if (token != null) await _register(token);
      }
    } catch (_) {
      // No Play Services, no network: the app works without push.
    }
    final pending = _pendingTap;
    _pendingTap = null;
    if (pending != null) _open(pending);
  }

  Future<void> _register(String token) async {
    try {
      await _ref.read(deviceRepositoryProvider).register(token: token, platform: _platform);
      _registeredToken = token;
    } catch (_) {
      // Retried on the next sign-in or token refresh.
    }
  }

  String get _platform => defaultTargetPlatform == TargetPlatform.iOS ? 'ios' : 'android';

  /// Stops this phone receiving the account's notifications. Called by
  /// `AuthController.logout` *before* the session is dropped, while the
  /// API still accepts the token. [canCallApi] is false when the session
  /// already expired: the local token is deleted anyway, which makes the
  /// old one invalid, and the backend forgets it on the next send.
  Future<void> signOut({required bool canCallApi}) async {
    if (!_enabled) return;
    final token = _registeredToken;
    _registeredToken = null;
    if (canCallApi && token != null) {
      try {
        await _ref.read(deviceRepositoryProvider).unregister(token).timeout(const Duration(seconds: 5));
      } catch (_) {
        // Signing out must never fail because of this.
      }
    }
    try {
      // ignore: deprecated_member_use
      await FirebaseMessaging.instance.deleteToken();
    } catch (_) {}
  }

  /// While the app is open the system does not show the notification, so
  /// the app does: a SnackBar with a way to the screen, and fresh data.
  void _onForeground(RemoteMessage message) {
    _refresh(message.data['job_id']);
    final notification = message.notification;
    final messenger = scaffoldMessengerKey.currentState;
    if (notification == null || messenger == null) return;
    messenger.showSnackBar(
      SnackBar(
        content: Text([notification.title, notification.body].whereType<String>().join('\n')),
        duration: const Duration(seconds: 6),
        action: SnackBarAction(label: 'Ver', onPressed: () => _open(message)),
      ),
    );
  }

  void _open(RemoteMessage message) {
    if (!_signedIn) {
      _pendingTap = message;
      return;
    }
    final jobId = message.data['job_id'];
    if (jobId == null) return;
    final route = routeForNotification(message.data['type'], jobId);
    if (route == null) return;
    _refresh(jobId);
    _ref.read(jobSessionControllerProvider.notifier).setJobId(jobId);
    _ref.read(appRouterProvider).push(route);
  }

  /// Whatever the notification is about has changed on the server.
  void _refresh(String? jobId) {
    _ref
      ..invalidate(clientHistoryProvider)
      ..invalidate(activeJobControllerProvider)
      ..invalidate(technicianJobsControllerProvider)
      ..invalidate(chatConversationsProvider);
    if (jobId != null) {
      _ref
        ..invalidate(jobOffersProvider(jobId))
        ..invalidate(chatMessagesProvider(jobId));
    }
  }
}

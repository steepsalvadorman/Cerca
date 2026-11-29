import 'package:firebase_core/firebase_core.dart';

/// Firebase settings, passed at build time so no `google-services.json`
/// has to live in the repository:
///
/// ```
/// flutter run \
///   --dart-define=FIREBASE_API_KEY=… \
///   --dart-define=FIREBASE_APP_ID=1:…:android:… \
///   --dart-define=FIREBASE_MESSAGING_SENDER_ID=… \
///   --dart-define=FIREBASE_PROJECT_ID=…
/// ```
///
/// The four values are in the Firebase console, Project settings → Your
/// apps → the Android app. Without them push notifications are simply
/// off and the rest of the app works the same (tests, CI builds).
class PushConfig {
  PushConfig._();

  static FirebaseOptions? fromEnvironment() {
    const apiKey = String.fromEnvironment('FIREBASE_API_KEY');
    const appId = String.fromEnvironment('FIREBASE_APP_ID');
    const senderId = String.fromEnvironment('FIREBASE_MESSAGING_SENDER_ID');
    const projectId = String.fromEnvironment('FIREBASE_PROJECT_ID');
    if (apiKey.isEmpty || appId.isEmpty || senderId.isEmpty || projectId.isEmpty) return null;
    return const FirebaseOptions(
      apiKey: apiKey,
      appId: appId,
      messagingSenderId: senderId,
      projectId: projectId,
    );
  }

  /// Starts Firebase if it is configured. Returns whether push is on.
  /// Never throws: a broken Firebase setup must not keep the app from
  /// opening.
  static Future<bool> initialize() async {
    final options = fromEnvironment();
    if (options == null) return false;
    try {
      await Firebase.initializeApp(options: options);
      return true;
    } catch (_) {
      return false;
    }
  }
}

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'core/router/app_router.dart';
import 'core/theme/app_theme.dart';
import 'features/notifications/application/push_config.dart';
import 'features/notifications/application/push_controller.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // Firebase only starts when the build carries its settings
  // (`PushConfig`); otherwise push stays off and nothing else changes.
  final pushEnabled = await PushConfig.initialize();
  runApp(
    ProviderScope(
      overrides: [pushEnabledProvider.overrideWithValue(pushEnabled)],
      child: const CercaApp(),
    ),
  );
}

class CercaApp extends ConsumerWidget {
  const CercaApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final router = ref.watch(appRouterProvider);
    // Lives as long as the app: registers this phone for notifications on
    // sign-in and opens the screen a tapped notification is about.
    ref.watch(pushControllerProvider);

    return MaterialApp.router(
      title: 'Cerca de Ti',
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light,
      routerConfig: router,
      scaffoldMessengerKey: scaffoldMessengerKey,
    );
  }
}

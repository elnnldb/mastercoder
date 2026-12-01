/// Lab 14-03 — Shortcuts / Actions for desktop
///
/// **WHY:** Desktop users expect ⌘N. Missing Shortcuts make Flutter desktop
/// feel like a phone app stretched. Focus autofocus is required for tests.
///
/// **WORKED EXAMPLE:** meta+N → `news: 1`. menuBarExpected true on desktop OSes.
///
/// **HARD MODE:** Blank Shortcuts/Actions; wire NewIntent blind.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class NewIntent extends Intent {
  const NewIntent();
}

class ShortcutHost extends StatefulWidget {
  const ShortcutHost({super.key});

  @override
  State<ShortcutHost> createState() => ShortcutHostState();
}

class ShortcutHostState extends State<ShortcutHost> {
  int news = 0;

  @override
  Widget build(BuildContext context) {
    return Shortcuts(
      shortcuts: const {
        SingleActivator(LogicalKeyboardKey.keyN, meta: true): NewIntent(),
      },
      child: Actions(
        actions: {
          NewIntent: CallbackAction<NewIntent>(
            onInvoke: (_) {
              setState(() => news++);
              return null;
            },
          ),
        },
        child: Focus(
          autofocus: true,
          child: Text('news: $news'),
        ),
      ),
    );
  }
}

bool menuBarExpected(TargetPlatform platform) {
  switch (platform) {
    case TargetPlatform.macOS:
    case TargetPlatform.linux:
    case TargetPlatform.windows:
      return true;
    default:
      return false;
  }
}

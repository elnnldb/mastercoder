/// Lab 06-01 — selective rebuild via ListenableBuilder
///
/// **WHY:** One fat setState on the shell rebuilds title + ticker + charts.
/// Selective listenables keep animations/ticks from storming unrelated UI.
///
/// **WORKED EXAMPLE:** Tap `tick` does not bump TitleView.buildCount; changing
/// `model.title` does and shows `'Hi'`.
///
/// **HARD MODE:** Blank TitleView/TickHost; prove title-only rebuild blind.
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

class AppModel {
  AppModel()
      : title = ValueNotifier('Hello'),
        tick = ValueNotifier(0);

  final ValueNotifier<String> title;
  final ValueNotifier<int> tick;

  void dispose() {
    title.dispose();
    tick.dispose();
  }
}

class TitleView extends StatelessWidget {
  const TitleView({super.key, required this.model});
  final AppModel model;

  static int buildCount = 0;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: model.title,
      builder: (context, _) {
        buildCount++;
        return Text(model.title.value);
      },
    );
  }
}

class TickHost extends StatelessWidget {
  const TickHost({super.key, required this.model});
  final AppModel model;

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        TitleView(model: model),
        TextButton(
          onPressed: () => model.tick.value++,
          child: const Text('tick'),
        ),
      ],
    );
  }
}

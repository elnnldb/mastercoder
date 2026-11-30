/// Lab 05-02 — GlobalKey to read FormState
///
/// **WHY:** Validate-from-outside (AppBar Save) needs a handle into FormState.
/// GlobalKey is the escape hatch — overuse it and you create god-objects.
///
/// **WORKED EXAMPLE:** Empty Submit → no `submitted:`; enter Ada →
/// `submitted: Ada`.
///
/// **HARD MODE:** Blank submit/build; wire Form + validator blind.
import 'package:flutter/material.dart';

class ProfileForm extends StatefulWidget {
  const ProfileForm({super.key});

  @override
  State<ProfileForm> createState() => ProfileFormState();
}

class ProfileFormState extends State<ProfileForm> {
  final formKey = GlobalKey<FormState>();
  String? submitted;
  final _controller = TextEditingController();

  void submit() {
    if (formKey.currentState?.validate() ?? false) {
      setState(() => submitted = _controller.text);
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Form(
      key: formKey,
      child: Column(
        children: [
          TextFormField(
            controller: _controller,
            validator: (v) => (v == null || v.isEmpty) ? 'required' : null,
          ),
          TextButton(onPressed: submit, child: const Text('Submit')),
          if (submitted != null) Text('submitted: $submitted'),
        ],
      ),
    );
  }
}

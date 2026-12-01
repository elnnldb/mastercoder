/// Lab 19-02 — desktop windowing
///
/// **WHY:** Closing a dirty desktop window without confirm loses work.
/// Resize updates geometry; requestClose(dirty) gates the quit.
///
/// **WORKED EXAMPLE:** resize 1024×768; dirty close → false; clean → true.
///
/// **HARD MODE:** Blank resize/requestClose; encode dirty gate blind.
class WindowState {
  WindowState({this.width = 800, this.height = 600});
  double width, height;
  bool closeConfirmed = false;

  void resize(double w, double h) {
    width = w;
    height = h;
  }

  bool requestClose({required bool dirty}) {
    if (dirty) {
      closeConfirmed = false;
      return false;
    }
    closeConfirmed = true;
    return true;
  }
}

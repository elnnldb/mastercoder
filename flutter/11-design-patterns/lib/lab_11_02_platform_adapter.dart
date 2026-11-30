/// Lab 11-02 — platform adapter
///
/// **WHY:** `dart:io` paths crash on web. Adapters behind a port keep domain
/// free of Platform ifs scattered in widgets.
///
/// **WORKED EXAMPLE:** io → `/tmp`, web → `/web_tmp`; select by platform string.
///
/// **HARD MODE:** Blank adapters + select; pick implementations blind.
abstract class PathProviderPort {
  String tempDir();
}

class IoPathAdapter implements PathProviderPort {
  @override
  String tempDir() => '/tmp';
}

class WebPathAdapter implements PathProviderPort {
  @override
  String tempDir() => '/web_tmp';
}

PathProviderPort selectAdapter(String platform) {
  switch (platform) {
    case 'io':
      return IoPathAdapter();
    case 'web':
      return WebPathAdapter();
    default:
      throw ArgumentError.value(platform);
  }
}

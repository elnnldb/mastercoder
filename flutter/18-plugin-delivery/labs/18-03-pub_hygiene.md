# Lab 18-03 — pub.dev publish hygiene

Written kata. Create `ANSWERS_18-03.md` beside this file.

## Prompts

1. Checklist before first publish (license, README, example, analysis_options, platforms).
2. Semver: you add an optional param to the platform interface — major/minor/patch? Why?
3. What does `publish_to: none` mean for app packages vs plugin packages?
4. Map to `18-01` federated layout: which package(s) publish?

## Constraints

- Reference pub.dev scoring dimensions you care about.

## Answers

## 1. First-publish checklist

- LICENSE (OSI), README with install + screenshot/GIF, `/example` that runs
- `analysis_options.yaml` (pedantic/lints), passing `dart analyze` / `flutter analyze`
- Platforms declared in pubspec; CHANGELOG; issue tracker URL
- No secrets in example; version 0.1.0 or 1.0.0 intentional

**pub.dev dimensions cared about:** follows flutter plugin conventions, supported platforms, documentation (dartdoc), up-to-date dependencies, pub points / likes as secondary.

## 2. Semver for optional platform-interface param

**Minor** (e.g. 1.1.0) if the new param is optional with a default and existing implementers compile unchanged. **Major** if the method signature is required on subclasses / breaks implementers of `battery_platform_interface`.

## 3. `publish_to: none`

App / internal packages: never published — correct. Plugin packages intended for pub.dev must **not** set `publish_to: none` on the packages you ship (app-facing + platform_interface + platform impls).

## 4. Map to 18-01

Publish: `battery`, `battery_platform_interface`, `battery_android`, `battery_ios`, `battery_web`. The app that *uses* the plugin stays private (`publish_to: none`).

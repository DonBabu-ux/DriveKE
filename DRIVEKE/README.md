# DRIVE KE source implementation

Authoritative design reference: [PROJECT_BRIEF.md](PROJECT_BRIEF.md).

This workspace is a Unity C# source project. The Unity Editor is not installed in this environment, so verification here is structural/static. Open the project in Unity 2022.3 LTS or newer to run EditMode tests and play scenes.

## Screen implementation order

1. Boot / Initialization — source implemented.
2. Main Menu — pending.
3. City Gameplay — pending.
4. Pause Menu — pending.
5. Garage — pending.
6. Dealership — pending.
7. Driving School — pending.
8. Mission Results — pending.
9. Driver Selection — pending.
10. Settings / Profile — pending.

Each screen gets its own analysis file before implementation, following the eight required identification points.

## Local validators

Run `node tools/validate-project.mjs` from `/root/projects` to check project structure, scene/script GUID linkage, source syntax balance, and required system contracts.

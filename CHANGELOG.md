# Changelog

## 0.1.1 - 2026-12-31

- Shared window library updated to craft-biz v0.3.13: AI keys kept in the system credential store instead of a plain text file, and a saved zoom that is applied correctly.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.

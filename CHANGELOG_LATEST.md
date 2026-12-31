# ShopCraft v0.1.1

## What is new

- Shared window library updated to craft-biz v0.3.13: AI keys kept in the system credential store instead of a plain text file, and a saved zoom that is applied correctly.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.

## Downloads (Windows x64)

- `shopcraft-0.1.1-setup.exe`: installer for your user account, no admin rights needed.
- `shopcraft-app.exe`: the desktop window.
- `shopcraft.exe`: command line and MCP server.
- `shopcraft-v0.1.1.mcpb`: extension for Claude Desktop.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.

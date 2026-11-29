//! What differs between the apps: the handler's class id, the command line tool that draws a
//! file, and how it is asked to.

use windows::core::GUID;

/// The handler's class id; the installer registers the same one.
pub const CLSID: GUID = GUID::from_u128(0x17f5824ffae8596d870aa4d9b604d9cd);
/// Installed beside the handler's DLL.
pub const TOOL: &str = "gridcraft-cli.exe";

/// The tool's arguments to draw the first page, slide or sheet of `input` into the PNG `output`.
pub fn arguments(input: &str, output: &str, size: u32) -> Vec<String> {
    let _ = size;
    vec!["thumbnail".into(), input.into(), output.into(), "--size".into(), size.to_string()]
}

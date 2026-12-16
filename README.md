# BlinkStick Ambilight
A BlinkStick ambilight service in Rust made for the BlinkStick Flex. 

Compatible with Linux and Windows.

## Description
The service captures your screen and communicates with the BlinkStick Flex to apply ambilight.

The screen capture is implemented with Pipewire on Linux and WGC on Windows.

In the middle there is a color processing algorithms which determines led colors to set based on the provided frame.

The BlinkStick communication is handled with USB HID feature reports, using the hidapi Rust crate.


## Getting started
### Dependencies
The following Rust crates are used:
- pipewire — Screen capture on Linux.
- windows-capture — Screen capture on Windows using WGC.
- ashpd — Communication with the Linux desktop screen-capture portal.
- tokio — Asynchronous runtime for Linux portal operations.
- hidapi — USB HID communication with the BlinkStick Flex.

### Installing & Executing
- Install Rust and run
# This project is a template to show how to use [Slint](https://github.com/slint-ui/slint) on multiples platforms.
## What does it support and how to start it ?
- Desktop (Linux, Windows, MacOS) with the desktop entry point, start it with ```cargo run --bin desktop``` or ```cargo build```
- Android, start it with ```./gradlew installDebug```, it should be recognized by Android Studio/android extension for intellij

I'd like to add iOs, but I don't have a mac to test it, so if you want to contribute, feel free to open a PR.
It don't get the motivation to include web, but feel free to open a PR if you want to add it.

## What did I use to make it ?
I'm running this on windows with IntelliJ IDEA with Rust, Android and Slint plugin. Slint plugin is far from perfect on this platform, but it works.
I feel like IntelliJ IDEA is the best IDE for Rust development targeting android.
Later, I might try Zed If I find a descent android integration.

## I could follow Slint documentation, any reason to use this template ?
cargo-nkd and xbuild don't expose all android related xml files, and permission management is not as easy as it should be.

## Some screenshots

If you tried android dev with Rust, you may know that Winit keyboard input are not working on android.
Luckily Slint does not use it and everything works fine.
Screen rotation works fine too.
![image](screenshots/phone.mp4)

The same thing running under Windows.
![image](screenshots/desktop.mp4)

## Disclaimer
I'm not an expert with gradle, and to be honest, to get this working, it was some trial and error.
If you can improve the gradle file in any way, feel free to open a PR.

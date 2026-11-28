<p align="center">
  <img src="app-icon.svg" alt="Zelux75" width="104">
</p>

<h1 align="center">Zelux75</h1>

<p align="center"><b>ไฟ RGB และเครื่องมือสำหรับ AULA F75 / S75 Pro</b><br>Open-source keyboard companion for AULA F75 and S75 Pro</p>

<p align="center">🇹🇭 ภาษาไทย · English &nbsp;|&nbsp; Noto Sans Thai · Google Sans Flex</p>

<p align="center">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-backend-black?logo=rust">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-green"></a>
</p>

> [!IMPORTANT]
> **โปรเจกต์อิสระ ไม่ใช่แอปอย่างเป็นทางการของ AULA** ปิดโปรแกรม AULA (`OemDrv.exe`) ก่อนเชื่อมต่อ และสำรองข้อมูลคีย์บอร์ดก่อนแก้การตั้งค่า
>
> **Independent project, not affiliated with AULA.** Quit `OemDrv.exe` before connecting and back up the keyboard before changing settings.

## 🇹🇭 เกี่ยวกับ Zelux75

Zelux75 เป็นแอปเดสก์ท็อปสำหรับตั้งค่าไฟ ปุ่ม มาโคร และฟีเจอร์เสริมของคีย์บอร์ด AULA โดยใช้ฐาน Tauri 2, Rust และ React จาก Lumen75

### ฟีเจอร์ที่มีในฐานแอป

- เอฟเฟกต์ไฟและสีต่อปุ่ม
- Animation และไฟตอบสนองเสียง; นำเข้า GIF/ภาพเคลื่อนไหวได้จากหน้า Animations
- Studio สำหรับ timeline จากโฟลเดอร์เฟรม, static layers และ composition `.klx`; นำเข้า Keylux keyframe layers ได้
- Rhai effect editor พร้อม operation limit และ App Profiles สำหรับสลับ `.klx` ตามโปรแกรมที่ใช้งาน
- ปรับ Color Calibration แยก Red/Green/Blue สำหรับไฟ streaming
- ตั้งค่า Keymap, Macro และอุปกรณ์
- รองรับ F75 ผ่าน USB, 2.4G, Bluetooth และ S75 Pro บางฟีเจอร์
- สำรองและกู้คืนข้อมูลคีย์บอร์ด

> Keylux generator layers ที่ยังไม่ bake เป็น keyframes ยังนำเข้าไม่ได้ และการเขียน Per-key ถาวรผ่านสาย USB ยังไม่เปิดใช้จนกว่าจะยืนยัน protocol อย่างปลอดภัย ฟีเจอร์เหล่านี้ไม่ถูกรวมใน build นี้

## 🇬🇧 About

Zelux75 is an independent desktop companion for AULA keyboards, based on the Lumen75 Tauri 2, Rust and React application.

### Available in the application base

- Built-in lighting effects and per-key colours
- Animations, animated image import and audio-reactive lighting
- Studio frame-folder timelines, static layers and `.klx` compositions (including Keylux keyframe layers)
- Sandboxed Rhai effects and foreground-app composition profiles
- RGB output calibration for streamed lighting
- Key mapping, macros and device settings
- F75 over USB, 2.4G and Bluetooth; selected S75 Pro features
- Keyboard backup and restore

> Wired permanent per-key writes are intentionally unavailable until their protocol safety has been verified.

## เริ่มต้นใช้งาน · Getting started

ต้องใช้ Windows 10/11, Node.js LTS, Rust และ Visual Studio C++ Build Tools

```powershell
npm install
npm run tauri dev
```

สร้างตัวติดตั้ง:

```powershell
npm run tauri build
```

## Typography

The application bundles **Noto Sans Thai** for Thai and **Google Sans Flex** for English locally, so the interface does not depend on a network font service.

## เครดิตและสัญญาอนุญาต

Zelux75 retains upstream license notices. The application base incorporates [Lumen75](https://github.com/whiskey00/lumen75) (MIT); [Keylux](https://github.com/SibteProf/keylux) is a design/reference source. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [LICENSE](LICENSE). AULA and keyboard model names are trademarks of their respective owner.

## Roadmap

See the [development guide](https://github.com/RoxyZ7/Zelux75) and repository issues for planned integration work. Firmware flashing is out of scope.

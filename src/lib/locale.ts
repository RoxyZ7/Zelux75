export type Language = "th" | "en";

const COPY: Record<string, string> = {
  "Lighting": "แสงไฟ", "Per-key": "สีรายปุ่ม", "Animations": "ภาพเคลื่อนไหว", "Studio": "สตูดิโอ",
  "Scripts": "สคริปต์", "Apps": "โปรไฟล์แอป", "Audio": "เสียง", "Games": "เกม", "Discord": "ดิสคอร์ด",
  "Keys": "ปุ่มกด", "Macros": "มาโคร", "Device": "อุปกรณ์", "Screen": "หน้าจอ",
  "Settings": "การตั้งค่า", "Stored on the keyboard.": "บันทึกไว้ในคีย์บอร์ด", "Side light": "ไฟด้านข้าง",
  "Language": "ภาษา", "Choose the interface language.": "เลือกภาษาที่ใช้ในแอป",
  "Fills top to bottom": "ไล่แสงจากบนลงล่าง", "Breathing": "ไฟหายใจ", "Always on": "ติดตลอด",
  "Knob": "ปุ่มหมุน", "Turn = volume, press = mute": "หมุนเพื่อปรับเสียง กดเพื่อปิดเสียง",
  "Turn = brightness, press = next effect": "หมุนเพื่อปรับความสว่าง กดเพื่อเปลี่ยนเอฟเฟกต์",
  "OS mode": "โหมดระบบปฏิบัติการ", "Same as Fn+W / Fn+Q / Fn+E": "เหมือนปุ่มลัด Fn+W / Fn+Q / Fn+E",
  "Windows": "วินโดวส์", "Android": "แอนดรอยด์", "Mac": "แมค", "Lock Windows key": "ล็อกปุ่ม Windows",
  "Same as Fn+Win": "เหมือนปุ่มลัด Fn+Win", "Sleep after": "เข้าสู่โหมดพักหลัง", "2.4G and Bluetooth only": "ใช้ได้เฉพาะ 2.4G และ Bluetooth",
  "Never": "ไม่พัก", "App": "แอปพลิเคชัน", "Animations and audio lighting run while Zelux75 does.": "เอฟเฟกต์ภาพและไฟตามเสียงทำงานขณะเปิด Zelux75",
  "Off": "ปิด", "Fill": "ติดค้าง",
  "Start with Windows": "เริ่มพร้อม Windows", "Starts hidden in the tray and resumes your animation": "เริ่มทำงานในถาดระบบและเล่นเอฟเฟกต์ต่อ",
  "Keep running in the tray": "ทำงานต่อในถาดระบบ", "Closing the window doesn't quit": "ปิดหน้าต่างแล้วแอปยังทำงานต่อ",
  "Pause animations when idle": "หยุดเอฟเฟกต์เมื่อไม่ได้ใช้งาน", "Lets the keyboard sleep; a key press resumes": "ให้คีย์บอร์ดพัก และกดปุ่มเพื่อทำงานต่อ",
  "Color calibration": "ปรับเทียบสี", "Adjust each LED channel to compensate for switch and keycap color. Applies to streamed lighting.": "ปรับสี LED ให้เหมาะกับสีสวิตช์และคีย์แคป มีผลกับเอฟเฟกต์ที่ส่งจากคอมพิวเตอร์",
  "Test white": "ทดสอบแสงสีขาว", "Send white test to keyboard": "ส่งไฟทดสอบสีขาวไปยังคีย์บอร์ด", "Reset 100%": "คืนค่า 100%",
  "Backup": "สำรองข้อมูล", "Back up…": "สำรองข้อมูล…", "Restore…": "กู้คืนข้อมูล…",
  "Auto": "อัตโนมัติ", "USB cable": "สาย USB", "2.4G dongle": "ตัวรับ 2.4G", "Bluetooth": "บลูทูธ", "Refresh": "รีเฟรช",
};

export function tr(text: string, language: Language): string {
  return language === "th" ? (COPY[text] ?? text) : text;
}

export function savedLanguage(): Language {
  return localStorage.getItem("zelux75.language") === "en" ? "en" : "th";
}

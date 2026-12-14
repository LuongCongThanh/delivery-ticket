# delivering-tickets

Skill đưa một ticket (Jira, GitHub issue hoặc file markdown) đi hết vòng: spec → plan → code → verify → review → ship → done. Chạy được với Claude Code, Codex và GitHub Copilot. Thuật ngữ: [GLOSSARY.md](GLOSSARY.md). Cách skill vận hành: [SKILL.md](SKILL.md).

## Yêu cầu

- Node.js ≥ 18.17 (các script không cần cài dependency).
- Git.
- Ít nhất một agent có trên `PATH`: `claude`, `codex` hoặc `copilot`.
- `npx` (đi kèm Node) để cài bộ companion skill `mattpocock/skills`.

## Cài global (một lần cho mỗi máy)

Cài global nghĩa là mọi agent trên máy đều thấy skill, ở mọi project.

### 1. Clone vào thư mục skill dùng chung

Codex và Copilot đọc skill ở `~/.agents/skills/`, nên clone thẳng vào đó.

macOS / Linux / Git Bash:

```bash
git clone https://github.com/LuongCongThanh/delivery-ticket.git ~/.agents/skills/delivering-tickets
cd ~/.agents/skills/delivering-tickets
```

PowerShell:

```powershell
git clone https://github.com/LuongCongThanh/delivery-ticket.git "$HOME\.agents\skills\delivering-tickets"
cd "$HOME\.agents\skills\delivering-tickets"
```

Tên thư mục phải là `delivering-tickets` (trùng `name` trong `SKILL.md`).

### 2. Kiểm tra

```bash
node scripts/install.mjs --check
```

Script tìm các agent trên `PATH` rồi in từng dòng:

| Dòng | Nghĩa |
| --- | --- |
| `SKILL OK <agent>` | agent đã thấy skill |
| `SKILL MISSING <agent>` | thiếu link, bước 3 sẽ tạo |
| `SKILL CONFLICT <agent>` | đã có thư mục cùng tên nhưng không phải skill này: dời nó đi rồi chạy lại |
| `COMPANION MISSING …` | thiếu companion skill, bước 3 sẽ cài |
| `DUPLICATE <agent>` | bộ `mattpocock/skills` được cài cả dạng plugin lẫn `npx skills`: bạn tự gỡ bản plugin |

Exit code 1 khi còn thứ gì thiếu.

### 3. Xem kế hoạch rồi áp dụng

```bash
node scripts/install.mjs           # chỉ in: sẽ link gì, sẽ chạy lệnh gì
node scripts/install.mjs --apply   # làm thật
```

`--apply` làm hai việc:

- Với Claude Code: tạo link `~/.claude/skills/delivering-tickets` → thư mục clone (trên Windows là junction, không cần quyền admin).
- Cài hoặc cập nhật companion skill: `npx -y skills add mattpocock/skills -g -a <agent> -y` cho agent còn thiếu, `npx -y skills update` khi đã có.

Khởi động lại phiên agent sau khi cài, vì agent nạp skill lúc bắt đầu phiên.

### 4. Xác nhận

```bash
node scripts/install.mjs --check   # mọi dòng là OK
npm test                           # test của chính skill
```

## Dùng trong một project

Mở agent ở thư mục gốc project rồi gọi skill với ticket:

```text
/delivering-tickets PROJ-260
/delivering-tickets https://github.com/org/repo/issues/45
/delivering-tickets docs/tickets/login.md
```

Hoặc nói tự nhiên: "làm ticket PROJ-260", "làm tiếp #45".

Lần đầu trong một project (chưa có `delivery.config.json`), skill chạy onboarding ([reference/onboarding.md](reference/onboarding.md)): quét project, đề xuất bảng cấu hình, và chỉ ghi file sau khi bạn duyệt. Muốn onboarding lại: thêm `--onboard`.

Các script onboarding có thể chạy tay từ thư mục gốc project (`<skill>` = đường dẫn tới skill, ví dụ `~/.agents/skills/delivering-tickets`):

```bash
node <skill>/scripts/onboard.mjs --scan > .delivery/onboarding-scan.json
node <skill>/scripts/install-hooks.mjs --guards commit-msg,pre-commit,pre-push --agent-hooks claude   # in kế hoạch
node <skill>/scripts/install-hooks.mjs --guards commit-msg,pre-commit,pre-push --agent-hooks claude --write
node <skill>/scripts/onboard.mjs --verify
```

Git hook được copy vào project (mặc định `.delivery/hooks/`) và từ đó thuộc về project; chi tiết ở [hook-templates/HOOKS.md](hook-templates/HOOKS.md).

## Cập nhật

```bash
cd ~/.agents/skills/delivering-tickets
git pull
node scripts/install.mjs --companions          # xem companion có gì mới
node scripts/install.mjs --companions --apply  # cập nhật companion
```

Link của Claude Code trỏ vào thư mục clone nên `git pull` là đủ cho skill; không cần link lại.

## Gỡ cài đặt

macOS / Linux / Git Bash:

```bash
rm ~/.claude/skills/delivering-tickets      # chỉ xoá link
rm -rf ~/.agents/skills/delivering-tickets  # xoá skill
```

PowerShell:

```powershell
(Get-Item "$HOME\.claude\skills\delivering-tickets").Delete()   # chỉ xoá junction, không đụng nội dung
Remove-Item -Recurse -Force "$HOME\.agents\skills\delivering-tickets"
```

Companion skill cài bằng `npx skills` thì gỡ bằng `npx skills remove`. File trong project (`delivery.config.json`, `.delivery/`, hook đã copy) giữ nguyên; xoá tay nếu không dùng nữa.

## Gặp sự cố

- **`AGENTS on this machine: none found on PATH`**: chưa có `claude`, `codex` hay `copilot` trên `PATH`. Cài agent hoặc thêm vào `PATH`, rồi chạy lại.
- **Agent không thấy skill**: chạy `--check`; nếu đã `OK` thì khởi động lại phiên agent.
- **`SKILL CONFLICT`**: `~/.claude/skills/delivering-tickets` hoặc `~/.agents/skills/delivering-tickets` đã có thứ khác. Đổi tên nó rồi chạy lại `--apply`.
- **Thử cài vào một home khác** (không đụng máy thật): đặt biến môi trường `DT_HOME=<thư mục>` trước khi chạy `install.mjs`.

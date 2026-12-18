# delivering-tickets

Skill đưa một ticket (Jira, GitHub issue hoặc file markdown) đi hết vòng: spec → plan → code → verify → review → ship → done. Chạy được với Claude Code, Codex và GitHub Copilot. Thuật ngữ: [GLOSSARY.md](GLOSSARY.md). Cách skill vận hành: [SKILL.md](SKILL.md).

## Kiểm chứng từ 0.4.0

- `dt onboard --scan` liệt kê skill trong project và cảnh báo khi các file hướng dẫn dùng lệnh test khác nhau hoặc có nhiều lockfile. Xác minh ngữ cảnh trước khi sửa.
- `dt verification-plan --key PROJ-260` xem trước các bước. Xem [quy tắc theo đường dẫn](reference/verification.md) để khai báo `gate.verification` cho từng project.
- `dt slice-gate --key PROJ-260 --label verify --trace` ghi `verification.json` bên cạnh state. Truyền thêm `--specs` khi ticket có E2E. Thiếu lệnh cho kiểm tra bắt buộc sẽ làm gate đỏ.
- `dt check-verification --key PROJ-260` kiểm tra kết quả và thay đổi kể từ lần verify. Ticket cũ có slice cần chạy lại verify nếu chưa có bản ghi. Sau khi sửa code, cập nhật evidence và review lại trước G2.
- `dt metrics --last 10` đọc 10 ticket theo thời gian sửa state gần nhất. [Cách tính](reference/state.md#delivery-metrics) giải thích dữ liệu thiếu và thời gian chờ.

## Làm việc giữa các agent từ 0.3.0

Dùng cùng thư mục làm việc, branch và mã ticket. Khi chuyển agent, chờ phiên trước lưu tiến độ và ngừng ghi. Phiên mới đọc `HANDOFF`, kiểm tra các quyết định và tiếp tục từ `next`. Nếu không xác định được agent, chạy lại `dt start-run --key PROJ-260 --agent codex` với tên phù hợp (`claude`, `codex` hoặc `copilot`). Xem [quy tắc thực thi](reference/runtime.md).

`dt companion --agent codex` kiểm kê tên skill. `dt companion --agent codex --name tdd` kiểm tra nội dung `SKILL.md` theo [tệp khóa](config/companions.lock.json) và trả về đúng đường dẫn cần đọc. Cập nhật bộ companion độc lập có thể gây `DRIFT`. Khi đó xem [cách xử lý](reference/companion-skills.md). Chỉ bước sử dụng skill bị ảnh hưởng.

Khi có việc mới tại G2, ticket quay lại code, kiểm thử, verify và review trước khi xin duyệt lại. Xem [bộ tình huống kiểm thử](evals/README.md).

## Yêu cầu

- Git và `curl` (có sẵn trên Windows 10 trở lên, macOS và hầu hết bản Linux).
- Ít nhất một agent có trên `PATH`: `claude`, `codex` hoặc `copilot`.

Không cần Node.js. Mọi lệnh của skill nằm trong một file thực thi là `dt`; installer tải bản dành cho máy bạn từ GitHub Releases và kiểm tra SHA-256 trước khi dùng. Nếu không tải được bản phát hành, installer tự build `dt` từ mã nguồn khi máy có [Rust](https://rustup.rs).

## Cài nhanh bằng một lệnh

Lệnh này clone [bản phát hành](https://github.com/LuongCongThanh/delivery-ticket/releases) mới nhất của skill (lần sau chạy lại thì nó cập nhật), tải `dt`, tạo link cho Claude Code và cài companion skill. Chạy xong, khởi động lại phiên agent.

| Phạm vi | Global (mọi project trên máy) | Chỉ project hiện tại (chạy ở thư mục gốc project) |
| --- | --- | --- |
| Skill nằm ở | `~/.agents/skills/delivering-tickets` | `<project>/.agents/skills/delivering-tickets` |
| Link cho Claude Code | `~/.claude/skills/delivering-tickets` | `<project>/.claude/skills/delivering-tickets` |
| Companion skill | clone vào `~/.agents/companions/`, link cho từng agent | dùng bản global nếu đã có, nếu chưa thì cài vào project |

### macOS / Linux (hoặc Git Bash trên Windows)

```bash
# Global
curl -fsSL https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.sh | bash

# Chỉ project hiện tại
curl -fsSL https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.sh | bash -s -- --project
```

### Windows (PowerShell)

```powershell
# Global
irm https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.ps1 | iex

# Chỉ project hiện tại
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.ps1))) -Project
```

### Khi repo còn private

`raw.githubusercontent.com` chỉ hoạt động với repo public. Khi `curl` không tải được `dt`, installer thử lại bằng `gh`. Với repo private, tải script qua [GitHub CLI](https://cli.github.com/) đã đăng nhập (`gh auth login`, rồi `gh auth setup-git` để `git clone` dùng cùng tài khoản):

```bash
# macOS / Linux: global, thêm "-s -- --project" sau bash để cài cho project
gh api repos/LuongCongThanh/delivery-ticket/contents/install.sh -H "Accept: application/vnd.github.raw" | bash
```

```powershell
# Windows: global
gh api repos/LuongCongThanh/delivery-ticket/contents/install.ps1 -H "Accept: application/vnd.github.raw" | Out-String | iex

# Windows: chỉ project hiện tại
& ([scriptblock]::Create((gh api repos/LuongCongThanh/delivery-ticket/contents/install.ps1 -H "Accept: application/vnd.github.raw" | Out-String))) -Project
```

### Tuỳ chọn

| bash | PowerShell | Tác dụng |
| --- | --- | --- |
| `--project` | `-Project` (hoặc `$env:DT_SCOPE='project'` khi dùng `\| iex`) | chỉ cài cho project |
| `--dir <path>` | `-Dir <path>` | project ở thư mục khác thư mục hiện tại |
| `--dry-run` | `-DryRun` | chỉ clone/cập nhật skill, lấy `dt` và in kế hoạch, chưa link, chưa cài |
| `DT_REF=<branch>` | `$env:DT_REF='<branch>'` | cài từ một branch hoặc tag; mặc định là bản phát hành mới nhất |
| `DT_REPO=<url>` | `$env:DT_REPO='<url>'` | cài từ fork hoặc mirror |
| `DT_RELEASE_BASE=<url>` | `$env:DT_RELEASE_BASE='<url>'` | tải `dt` từ mirror: `<url>/v<version>/<file>`, và `<url>/latest` chứa tag mới nhất |

Khi cài cho project, `.agents/skills/delivering-tickets` là một bản git clone riêng, và `.claude/skills/delivering-tickets` là link. Nếu chưa có trong `.gitignore`, installer sẽ in dòng `NOTE`. Thường nên ignore cả hai đường dẫn này. Chỉ commit chúng khi bạn chủ động muốn vendor skill vào repo.

## Cài global thủ công (từng bước)

Làm theo các bước dưới nếu bạn muốn xem kế hoạch trước khi cho script thay đổi máy.

### 1. Clone vào thư mục skill dùng chung

Codex và Copilot đọc skill ở `~/.agents/skills/`, nên clone thẳng vào đó. Thay `<tag>` bằng tag mới nhất ở trang [Releases](https://github.com/LuongCongThanh/delivery-ticket/releases).

macOS / Linux / Git Bash:

```bash
git clone --branch <tag> https://github.com/LuongCongThanh/delivery-ticket.git ~/.agents/skills/delivering-tickets
cd ~/.agents/skills/delivering-tickets
```

PowerShell:

```powershell
git clone --branch '<tag>' https://github.com/LuongCongThanh/delivery-ticket.git "$HOME\.agents\skills\delivering-tickets"
cd "$HOME\.agents\skills\delivering-tickets"
```

Tên thư mục phải là `delivering-tickets` (trùng `name` trong `SKILL.md`).

### 2. Lấy `dt`

Tải từ trang [Releases](https://github.com/LuongCongThanh/delivery-ticket/releases) file của máy bạn (`dt-<windows|linux|macos>-<x64|arm64>`, Windows có thêm `.exe`) cùng `SHA256SUMS`. Đối chiếu checksum, rồi đặt cả hai vào thư mục `bin/` của skill, đổi tên file thực thi thành `dt` (`dt.exe` trên Windows) và `chmod +x` trên macOS / Linux. Hoặc [build từ mã nguồn](rust/README.md#check-a-change).

### 3. Kiểm tra

```bash
bin/dt install --check        # PowerShell: .\bin\dt.exe install --check
```

Lệnh này tìm các agent trên `PATH` rồi in từng dòng:

| Dòng | Nghĩa |
| --- | --- |
| `SKILL OK <agent>` | agent đã thấy skill |
| `SKILL MISSING <agent>` | thiếu link, bước 4 sẽ tạo |
| `SKILL CONFLICT <agent>` | đã có thư mục cùng tên nhưng không phải skill này: dời nó đi rồi chạy lại |
| `COMPANION MISSING …` | thiếu companion skill, bước 4 sẽ cài |
| `DUPLICATE <agent>` | bộ `mattpocock/skills` được cài hai lần (dạng plugin và dạng thư mục skill): lệnh `companion --name` sẽ chọn bản khớp với tệp khóa |
| `AMBIGUOUS …` | cả Git lẫn `npx skills` đang quản lý bộ này: gỡ một bên rồi chạy lại |

Exit code 1 khi còn thứ gì thiếu.

### 4. Xem kế hoạch rồi áp dụng

```bash
bin/dt install           # chỉ in: sẽ link gì, sẽ chạy lệnh gì
bin/dt install --apply   # làm thật
```

`--apply` làm hai việc:

- Với Claude Code: tạo link `~/.claude/skills/delivering-tickets` → thư mục clone (trên Windows là junction, không cần quyền admin).
- Cài hoặc cập nhật companion skill bằng Git: clone `mattpocock/skills` vào `~/.agents/companions/` rồi link các skill cần dùng. Nếu bạn đã cài bộ này bằng `npx skills`, lệnh giữ nguyên cách đó và cập nhật bằng npx. Muốn cài mới bằng npx (cần Node.js): thêm `--npx`.

Khởi động lại phiên agent sau khi cài, vì agent nạp skill lúc bắt đầu phiên.

### 5. Xác nhận

```bash
bin/dt install --check   # mọi dòng là OK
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

Các lệnh onboarding có thể chạy tay từ thư mục gốc project (`<skill>` = đường dẫn tới skill, ví dụ `~/.agents/skills/delivering-tickets`):

```bash
<skill>/bin/dt onboard --scan > .delivery/onboarding-scan.json
<skill>/bin/dt install-hooks --guards commit-msg,pre-commit,pre-push --agent-hooks claude   # in kế hoạch
<skill>/bin/dt install-hooks --guards commit-msg,pre-commit,pre-push --agent-hooks claude --write
<skill>/bin/dt onboard --verify
```

Git hook chạy qua `.delivery/hooks/dt.sh` với đúng phiên bản `dt` ghi trong `.delivery/hooks/dt.lock`. Commit cả thư mục này. Mỗi người clone project chạy một lần lệnh dưới đây, không cần cài skill hay agent:

```bash
sh .delivery/hooks/dt.sh setup
```

Chi tiết ở [hook-templates/HOOKS.md](hook-templates/HOOKS.md).

### Project đã cấu hình với bản Node.js cũ

Ticket đang làm dở, `state.json` và `delivery.config.json` dùng tiếp được. Cần đổi hai thứ:

1. **Lệnh trong `delivery.config.json`**: `node {skill}/…/<tên>.mjs …` thành `{dt} <tên> …`. `start-run` và `<skill>/bin/dt onboard --verify` in từng dòng phải đổi kèm lệnh thay thế.
2. **Hook**: hook `.mjs` cũ trong project vẫn chạy nếu máy có Node.js. Chuyển sang `dt` bằng `<skill>/bin/dt install-hooks --upgrade --write`, rồi xoá các file cũ được nêu ở dòng `NOTE` và commit. Nếu project từng sửa tay hook cũ, chuyển phần sửa đó vào config trước khi xoá.

## Cập nhật

Trong agent, gọi `/delivering-tickets --update`. Hoặc chạy trong terminal:

```bash
~/.agents/skills/delivering-tickets/bin/dt update --check   # chỉ xem có bản mới không (exit code 1 khi có)
~/.agents/skills/delivering-tickets/bin/dt update           # cập nhật
```

```powershell
& "$HOME\.agents\skills\delivering-tickets\bin\dt.exe" update
```

Lệnh này đưa skill, `dt` và companion skill lên bản phát hành mới nhất, rồi in những thay đổi kể từ bản đang dùng. Chạy xong, khởi động lại phiên agent.

- **Nhiều repo, nhiều máy**: bản global dùng chung cho mọi project, nên mỗi máy chỉ cần chạy một lần. Project nào cài skill riêng thì chạy thêm ở thư mục gốc project: `.agents/skills/delivering-tickets/bin/dt update --project`.
- **Bản cài cũ chưa có lệnh `update`**: chạy lại lệnh cài một dòng ở trên, một lần.
- **Thư mục skill có thay đổi chưa commit, commit chưa push, hoặc đang ở branch phát triển**: lệnh dừng và không đổi gì. Nếu không tải được hoặc sai checksum, bản cũ cũng giữ nguyên.
- **Hook của từng project** giữ phiên bản đã ghi. Khi project đó dùng bản cũ hơn, lệnh in sẵn câu lệnh nâng cấp (`install-hooks --upgrade --write`) để bạn tự chạy.

### Quay về bản cũ

Chạy lệnh cài một dòng với `DT_REF` là tag cần dùng:

```bash
curl -fsSL https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.sh | DT_REF=<tag> bash
```

```powershell
$env:DT_REF = '<tag>'; irm https://raw.githubusercontent.com/LuongCongThanh/delivery-ticket/main/install.ps1 | iex; $env:DT_REF = ''
```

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

Nếu đã cài cho một project, xoá `<project>/.claude/skills/delivering-tickets` (link) và `<project>/.agents/skills/delivering-tickets` theo cách tương tự.

Companion skill cài bằng Git: xoá các link trỏ vào `~/.agents/companions/` trong `~/.claude/skills/` và `~/.agents/skills/`, rồi xoá thư mục đó. Cài bằng `npx skills` thì gỡ bằng `npx skills remove`. Cache của hook nằm ở `~/.cache/delivering-tickets/`. File trong project (`delivery.config.json`, `.delivery/`, hook đã copy) giữ nguyên; xoá tay nếu không dùng nữa.

## Gặp sự cố

- **`AGENTS on this machine: none found on PATH`**: chưa có `claude`, `codex` hay `copilot` trên `PATH`. Cài agent hoặc thêm vào `PATH`, rồi chạy lại.
- **Agent không thấy skill**: chạy `--check`; nếu đã `OK` thì khởi động lại phiên agent.
- **`SKILL CONFLICT`**: `~/.claude/skills/delivering-tickets` hoặc `~/.agents/skills/delivering-tickets` đã có thứ khác. Đổi tên nó rồi chạy lại `--apply`.
- **Thử cài vào một home khác** (không đụng máy thật): đặt biến môi trường `DT_HOME=<thư mục>` trước khi chạy installer hoặc `dt install`.
- **`cannot find the latest release …`**: mất mạng, hoặc repo private mà `gh` chưa đăng nhập.
- **`cannot download release …`**: chưa có bản phát hành cho phiên bản này, mất mạng, hoặc repo private mà `gh` chưa đăng nhập. Cài [Rust](https://rustup.rs) để installer tự build.
- **`dt … is not set up on this machine`** khi commit: chạy `sh .delivery/hooks/dt.sh setup`.

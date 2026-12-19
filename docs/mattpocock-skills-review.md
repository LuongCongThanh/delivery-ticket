# Review skill mới của Matt Pocock

## Phạm vi

Đối chiếu catalog hiện tại của `mattpocock/skills` với flow `delivery-ticket`.

- Guide cũ: commit `0cf239c` (2026-12-16).
- Catalog hiện tại: commit `349eb1` trên `main`.
- Catalog hiện tại có 39 skill.
- Giữa hai commit không thêm hoặc bớt skill; chỉ `wayfinder` và `wizard` thay đổi.

Kết luận chính: **không thêm `perfect-docs` vào companion table**. Chỉ dùng ad-hoc nếu repo sau này có docs site. `wayfinder` và `wizard` có thể dùng ở ngoài core flow, nhưng chưa nên thêm vào companion table mặc định.

## Những điểm guide đã chỉ ra nhưng flow chưa đáp ứng

- `setup-matt-pocock-skills` đề xuất `GLOSSARY-MAP.md` khi project có nhiều bounded context. `delivery-ticket` đã scan `GLOSSARY-MAP.md`, nhưng config chỉ có `glossaryPath` một file. Nếu project đa-context, cần quyết định cách map tới từng glossary; chưa nên giả định một `glossaryPath`.
- Guide ghi `domain-modeling` sẽ tạo ADR mới và bỏ ADR cũ khi quyết định đảo ngược. Đây vẫn là thay đổi pending trong `.changeset`, chưa có trong source skill đang pin. Không tự áp dụng trước khi upstream publish.
- Guide ghi `grilling` không hỏi khi subagent còn tra cứu. Source đang pin ở commit `0cf239c` đã có hành vi này; không cần đổi.
- Guide ghi `prototype` phải đọc `LOGIC.md` hoặc `UI.md`. Source đang pin ở commit `0cf239c` đã có hành vi này; flow hiện tại chỉ cần gọi companion tại đúng thời điểm.

### Thay đổi upstream sau guide

- `wayfinder`: research ticket luôn chặn grilling ticket dùng kết quả đó; khi không còn frontier, skill hỏi cách đưa `Not yet specified` thành ticket thay vì kết thúc sớm.
- `wizard`: template xử lý `.env` đã lưu nhưng không decode an toàn bằng cách hỏi người dùng nhập lại, tránh dùng giá trị sai.

## Đánh giá theo skill

| Skill | Có giúp `delivery-ticket`? | Quyết định |
| --- | --- | --- |
| `perfect-docs` | Có, cho tài liệu công khai: quick start, guide/reference, cross-link, redirect và kiểm tra ví dụ. | Không thêm companion table. Chỉ dùng ad-hoc nếu repo có docs site. Không dùng cho skill, phase, reference hoặc instruction. |
| `wayfinder` | Có, nhưng chỉ khi một ý tưởng quá lớn và chưa biết cách chia quyết định. Nó tạo map và decision tickets trên ticket tracker. | Không thêm core. Có thể dùng trước `delivery-ticket` để biến ý tưởng lớn thành ticket/decision; sau đó mỗi ticket chạy flow hiện tại. |
| `wizard` | Có, cho setup, credential, migration hoặc cutover cần người dùng bấm dashboard/copy secret. | Không thêm core. Có thể dùng tùy chọn ở onboarding hoặc blocker khi cần một script hướng dẫn con người. |
| `triage` | Có một phần, khi ticket/PR bên ngoài chưa đủ điều kiện để delivery. | Không thêm core. Flow hiện tại đã hỏi gap và xác định bug; triage chỉ hữu ích trước khi ticket được chấp nhận. |
| `software-factory` | Không trực tiếp. Nó thiết kế một hệ thống agent chạy ticket/PR/schedule tự động. | Không dùng. `delivery-ticket` là flow một ticket, không phải factory. |
| `ea` | Không. EA giao việc cho subagent và ghi wiki; flow hiện tại đã có role, gate, state và resume. | Không dùng. Dùng EA sẽ tạo hai lớp orchestration và làm gate khó kiểm soát. |
| `loop-me` | Không. Nó thiết kế workflow lặp trong đời sống hoặc workspace cá nhân. | Không dùng. |
| `claude-handoff` | Không. Nó là handoff riêng cho Claude. | Không dùng. `delivery-ticket` đã hỗ trợ resume và handoff cross-agent. |
| `setup-ts-deep-modules` | Có thể hữu ích cho project TypeScript có deep module, nhưng không phải nhu cầu chung. | Không thêm core. Có thể là capability riêng nếu project thực sự dùng dependency-cruiser và cần rule này. |
| `grill-with-docs` | Chỉ là router của `grilling` + `domain-modeling`. | Không dùng. Flow hiện tại đã gọi hai skill theo phase. |
| `grill-me` | Không cần repo, glossary hoặc ADR. | Không dùng. |
| `wait-what` | Có thể diễn giải câu trả lời mơ hồ. | Không dùng. `grilling` và runtime question rules đã bao phủ. |
| `to-questionnaire` | Chỉ phù hợp khi hỏi người khác bất đồng bộ. | Không dùng. `delivery-ticket` hỏi trực tiếp tại gate. |
| `to-spec` / `to-tickets` | Trùng phase 1 spec, phase 2 plan và slice table. | Không dùng. Hai skill này sẽ tạo một source-of-truth thứ hai. |
| `implement` / `implement-spec` | Trùng core flow: TDD, code, test, review, commit. | Không dùng. `delivery-ticket` có state, gate, evidence và resume sâu hơn. |
| `ask-matt` | Chỉ định tuyến skill. | Không dùng. Flow đã có routing cố định. |
| `handoff` | Chỉ nén context thành handoff Markdown. | Không dùng. `delivery-ticket` đã có `reference/resume.md` và state. |
| `teach` | Tạo workspace học nhiều session. | Không dùng. |
| `improve-codebase-architecture` | Có thể tìm cơ hội deep-module. | Không dùng. `codebase-design` đã dùng cho interface/module trong phase 2. |
| `git-guardrails-claude-code` | Chỉ dành cho Claude Code và chặn Git operation. | Không dùng. Flow có guard cross-agent và hook của project. |
| `writing-beats` / `writing-fragments` / `writing-shape` | Là workflow viết sáng tạo hoặc khám phá chất liệu. | Không dùng. |
| `migrate-to-shoehorn` | Chỉ chuyển test assertion sang `@total-typescript/shoehorn`. | Không dùng. |
| `scaffold-exercises` | Chỉ tạo exercise repository. | Không dùng. |

## Skill nên thêm

### `perfect-docs`

Không thêm vào companion table hoặc core flow. Chỉ dùng ad-hoc khi repo có docs site.

Trigger:

- Ticket thay đổi tài liệu công khai.
- Công việc cần quick start, guide/reference, cấu trúc thông tin, cross-link hoặc redirect.
- Tài liệu có một docs site hoặc README đủ lớn để cần các vấn đề này.

Không trigger:

- `SKILL.md`, phase, reference, template hoặc instruction của agent.
- Glossary, ADR hoặc changelog.
- Chỉ sửa prose mà không có vấn đề cấu trúc.

Nếu sau này cần dùng thường xuyên, phải pin source revision và SHA-256 trước khi thêm companion.

### `wayfinder`

Chỉ dùng trước flow khi:

- Công việc quá lớn cho một ticket hoặc một session.
- Đích đến chưa rõ.
- Cần nhiều quyết định có blocker và ticket tracker.

Sau khi map ra quyết định/ticket, mỗi ticket mới chạy `delivery-ticket`. Không gọi `wayfinder` trong phase 1 hoặc phase 2 của một ticket đã rõ.

### `wizard`

Chỉ dùng khi người dùng phải tự làm setup hoặc cutover:

- Tạo credential hoặc secret.
- Bấm dashboard.
- Chạy migration một lần.
- Chuyển environment.

Không dùng khi agent có thể làm toàn bộ bước. Nếu dùng, script phải là một artifact tạm hoặc được commit theo quyết định của người dùng.

## Tên skill cần cập nhật

- `chief-of-staff` → `ea`.
- `setup-pre-commit` → đã bị gỡ; không có skill thay thế.

Đã cập nhật `reference/companion-skills.md` để dùng `ea` và bỏ `setup-pre-commit`.

## Khuyến nghị cuối

1. Giữ các companion hiện tại; không thêm `software-factory`, `ea`, `loop-me`, `implement`, `implement-spec`, `grill-me`, `wait-what`, `to-questionnaire`, `handoff`, `teach` hoặc các skill viết sáng tạo.
2. Không thêm `perfect-docs` vào companion table; chỉ dùng ad-hoc cho docs site.
3. Xem xét `wayfinder` như pre-flow riêng, không nối vào core.
4. Xem xét `wizard` như companion tùy chọn cho manual setup/cutover.
5. Khi upstream publish thay đổi mới, chỉ cập nhật lock và chạy test companion resolution; không tự áp dụng thay đổi từ `.changeset`.

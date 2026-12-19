# Perfect Docs và Writing for Agents

## Quyết định

Không thêm `perfect-docs` vào companion table hoặc core flow. Chỉ dùng ad-hoc khi repo thật sự có docs site.

Giữ `writing-for-agents` cho các file agent đọc: skill, phase, reference, template và instruction của agent.

## Phân loại file

| File hoặc khu vực | Skill dùng | Lý do |
| --- | --- | --- |
| `README.md` | `perfect-docs` | Tài liệu onboarding công khai. Có thể cải thiện quick start, guide, tách reference và link. |
| `rust/README.md` | `perfect-docs` khi cần sửa cấu trúc thông tin | Đây là developer guide, nhưng file hiện tại nhỏ và đã theo nhiệm vụ. |
| `SKILL.md`, `phases/`, `reference/`, `templates/`, `capabilities/` | `writing-for-agents` | Các file này điều khiển hành vi agent. Context pointer, disclosure và tiêu chí hoàn tất quan trọng hơn cấu trúc docs site. |
| `reference/companion-skills.md` | `writing-for-agents` | File này định tuyến và giải quyết companion cho agent. |
| `GLOSSARY.md`, `docs/adr/` | `domain-modeling` | File này ghi thuật ngữ và quyết định, không phải cấu trúc tài liệu công khai. |
| `CHANGELOG.md`, `docs/DESIGN.md` | Không dùng companion | Đây là lịch sử hoặc ghi chép thiết kế. Dùng review và quy tắc project hiện có. |

## Dòng companion nếu sau này cần thêm

```markdown
| `perfect-docs` | ticket chỉ về docs hoặc có docs trong phạm vi | Tài liệu công khai dành cho người đọc: quick start, tách guide/reference, cấu trúc thông tin, cross-link và redirect. Không dùng cho instruction của agent. |
```

Dùng trigger hẹp:

- Ticket thay đổi tài liệu công khai.
- Công việc cần sửa cấu trúc, điều hướng, quick start, tách guide/reference, cross-link hoặc redirect.
- Mục tiêu là docs site hoặc README đủ lớn để cần các vấn đề trên.

Không dùng khi:

- Sửa skill, phase, reference hoặc instruction của agent.
- Sửa glossary, ADR hoặc changelog.
- Chỉ sửa prose mà không có vấn đề cấu trúc thông tin.

## Cách tích hợp

1. Chỉ thêm entry sau khi `perfect-docs` ổn định để pin.
2. Thêm source revision và SHA-256 vào `config/companions.lock.json`.
3. Tạo install path riêng vì skill này đang in-progress và chưa nằm trong plugin collection.
4. Resolve tại thời điểm dùng, như các companion hiện có.
5. Giữ `writing-for-agents` trong flow cho tài liệu agent đọc.

## Câu hỏi để review

Có nên dùng `perfect-docs` chỉ cho tài liệu công khai, hay cũng dùng cho developer guide trong repo như `rust/README.md`?

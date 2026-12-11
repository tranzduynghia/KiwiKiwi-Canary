"""Bản tham chiếu Python cố định để kiểm thử tương đương."""

def chunk_text(text: str, limit: int = 1900) -> list[str]:
    """Chia văn bản dài thành nhiều đoạn phù hợp giới hạn Discord (<= 2000 ký tự), tự đóng/mở lại khối code ```."""
    safe_limit = max(20, min(int(limit), 1988))
    chunks: list[str] = []
    reopen_code_block = False
    remaining = text
    while len(remaining) > safe_limit:
        prefix = "```\n" if reopen_code_block else ""
        # Dự phòng tối đa 4 ký tự cho "\n```" nếu khối code bị cắt ngang
        slice_limit = max(12, safe_limit - len(prefix) - 4)
        if len(prefix) + len(remaining) <= safe_limit and remaining.count("```") % 2 == (1 if reopen_code_block else 0):
            break
        cut = remaining.rfind("\n", 0, slice_limit)
        if cut < slice_limit * 0.5:
            cut = remaining.rfind(" ", 0, slice_limit)
        if cut < slice_limit * 0.5:
            cut = slice_limit
        piece, remaining = remaining[:cut], remaining[cut:].lstrip("\n")
        if reopen_code_block:
            piece = prefix + piece
        reopen_code_block = piece.count("```") % 2 == 1
        if reopen_code_block:
            piece += "\n```"
        chunks.append(piece[:2000])
    if remaining.strip():
        tail_piece = ("```\n" + remaining) if reopen_code_block else remaining
        while len(tail_piece) > 2000:
            chunks.append(tail_piece[:1996] + ("\n```" if tail_piece[:1996].count("```") % 2 == 1 else ""))
            tail_piece = tail_piece[1996:]
        if tail_piece.strip():
            chunks.append(tail_piece)
    return chunks



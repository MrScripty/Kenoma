# Fonts bundled with the desktop application

| File | What | Source | Licence |
| --- | --- | --- | --- |
| `DejaVuSans.ttf` | DejaVu Sans 2.37, unchanged | `ttf/DejaVuSans.ttf` from the upstream release `dejavu-fonts-ttf-2.37.zip`, <https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37> (zip SHA-256 `7576310b219e04159d35ff61dd4a4ec4cdba4f35c00e002a136f00e96a908b0a`; font SHA-256 `7da195a74c55bef988d0d48f9508bd5d849425c1770dba5d7bfc6ce9ed848954`) | Bitstream Vera licence (Bitstream, Inc.), with the DejaVu changes in the public domain and the Arev glyphs under Tavmjong Bah's licence of the same terms: `LICENSE-DejaVu.txt`, the release's `LICENSE` unchanged |

**Why:** the definitions of the stress quantities write mean quantities with a combining macron (λ̄, w̄′) and use ⊗, ∫, ‖ and similar marks; egui's default fonts lack the combining macron, which showed as a box (P8 report, §4.6). `src/fonts.rs` adds DejaVu Sans as the last fallback, so only characters egui's own fonts lack are drawn from it.

**Terms that apply here:** the licence lets the font be reproduced and distributed with software, including inside a larger package that is sold, provided its copyright and trademark notices and the permission notice go with every copy (hence `LICENSE-DejaVu.txt` beside it, and the font's credit in the player's credits). A modified font must be renamed so that its name contains neither "Bitstream" nor "Vera"; the file here is not modified, so no renaming applies. No copy of the font may be sold by itself.

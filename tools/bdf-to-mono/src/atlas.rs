use core::ops;
use embedded_graphics::mono_font::mapping::GlyphMapping;

const ASCII_OFFSET: usize = *NamedUnicodeBlock::Ascii.range().start() as usize;

impl GlyphMapping for FontAtlasData {
    fn index(&self, c: char) -> usize {
        self.find(c).unwrap_or(0)
    }
}

/// Named Unicode blocks with predefined ranges for font generation
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NamedUnicodeBlock {
    Ascii,            // 0x0020..=0x007F
    Latin1,           // 0x00A0..=0x00FF
    BlockElements,    // 0x2580..=0x259F
    BoxDrawing,       // 0x2500..=0x257F
    Miscellaneous,    // 0x2600..=0x26FF
    BraillePatterns,  // 0x2800..=0x28FF
    CurrencySymbols,  // 0x20A0..=0x20CF
    Dingbats,         // 0x2700..=0x27BF
    SymbolsAndArrows, // 0x2B00..=0x2BFF
    TransportAndMap,  // 0x1F680..=0x1F6FF
    Pictographs,      // 0x1F300..=0x1F5FF
}

/// Font atlas containing Unicode blocks and additional symbols for glyph lookup
pub struct FontAtlasData {
    blocks: Vec<UnicodeBlock>,
    other_symbols: Vec<char>, // sorted
}

impl NamedUnicodeBlock {
    /// Returns all available Unicode blocks
    pub const fn all() -> &'static [Self] {
        &[
            Self::Ascii,
            Self::Latin1,
            Self::BlockElements,
            Self::BoxDrawing,
            Self::Miscellaneous,
            Self::BraillePatterns,
            Self::CurrencySymbols,
            Self::Dingbats,
            Self::SymbolsAndArrows,
            Self::TransportAndMap,
            Self::Pictographs,
        ]
    }

    /// Returns the Unicode range for this block
    pub const fn range(&self) -> ops::RangeInclusive<char> {
        match self {
            Self::Ascii            => '\u{0020}'..='\u{007F}',
            Self::Latin1           => '\u{00A0}'..='\u{00FF}',
            Self::BoxDrawing       => '\u{2500}'..='\u{257F}',
            Self::BlockElements    => '\u{2580}'..='\u{259F}',
            Self::Miscellaneous    => '\u{2600}'..='\u{26FF}',
            Self::BraillePatterns  => '\u{2800}'..='\u{28FF}',
            Self::CurrencySymbols  => '\u{20A0}'..='\u{20CF}',
            Self::Dingbats         => '\u{2700}'..='\u{27BF}',
            Self::SymbolsAndArrows => '\u{2B00}'..='\u{2BFF}',
            Self::Pictographs      => '\u{1F300}'..='\u{1F5FF}',
            Self::TransportAndMap  => '\u{1F680}'..='\u{1F6FF}',
        }
    }

    /// Returns the number of characters in this block
    pub const fn len(&self) -> usize {
        let r = self.range();
        *r.end() as usize - *r.start() as usize + 1
    }

    /// Checks if the symbol is within this block's range
    pub fn contains(&self, symbol: char) -> bool {
        self.range().contains(&symbol)
    }
}


impl FontAtlasData {
    /// Creates a new font atlas from Unicode blocks and additional symbols
    pub fn new(blocks: &[NamedUnicodeBlock], other_symbols: &[char]) -> Self {
        if !blocks.contains(&NamedUnicodeBlock::Ascii) {
            panic!("FontAtlasData must include the ASCII block");
        }

        let mut other_symbols = other_symbols.to_vec();
        other_symbols.sort_unstable();
        other_symbols.dedup();

        let mut blocks = blocks.to_vec();
        blocks.sort_unstable();
        blocks.dedup();

        Self {
            blocks: into_unicode_blocks(blocks),
            other_symbols,
        }
    }

    /// Returns total number of glyphs in the atlas
    pub fn len(&self) -> usize {
        let block_len: usize = self
            .blocks
            .last()
            .map(|b| b.len() + b.base_offset as usize)
            .unwrap_or(0);

        block_len + self.other_symbols.len()
    }

    /// Iterates over all characters in the atlas
    pub fn iter(&self) -> impl Iterator<Item=char> + '_ {
        self.blocks.iter().flat_map(|b| b.iter()).chain(self.other_symbols.iter().copied())
    }

    /// Checks if the atlas contains the given symbol
    pub fn contains(&self, symbol: char) -> bool {
        self.blocks.iter().any(|b| b.contains(symbol))
            || self.other_symbols.binary_search(&symbol).is_ok()
    }

    /// Finds the glyph index for a character, returns None if not found
    pub fn find(&self, symbol: char) -> Option<usize> {
        // ca 70% faster with ASCII fast path in benchmarks
        if symbol.is_ascii() {
            return Some(symbol as usize - ASCII_OFFSET);
        }

        self.blocks
            .iter()
            .skip(1) // skip ASCII block, handled above
            .find_map(|b| b.try_index(symbol))
            .or_else(|| self.index_of_other_symbol(symbol))
    }

    fn index_of_other_symbol(&self, symbol: char) -> Option<usize> {
        match self.other_symbols.binary_search(&symbol) {
            Ok(idx) => {
                let other_symbols_offset: usize = self
                    .blocks
                    .last()
                    .map(|b| b.base_offset as usize + b.len())
                    .unwrap_or(0);

                Some(other_symbols_offset + idx)
            }
            Err(_) => None,
        }
    }
}

/// A Unicode block with base offset for glyph indexing
#[derive(Debug, Clone)]
pub struct UnicodeBlock {
    base_offset: u32,
    range: ops::RangeInclusive<char>,
}

impl UnicodeBlock {
    pub fn contains(&self, symbol: char) -> bool {
        let c = symbol as u32;

        // since blocks are stored in ascending order, we can bail early by
        // checking the upper bound first
        c <= *self.range.end() as u32 && c >= *self.range.start() as u32
    }

    /// Returns the glyph index for the symbol if it's in this block
    pub fn try_index(&self, symbol: char) -> Option<usize> {
        if self.contains(symbol) {
            let offset = symbol as usize - *self.range.start() as usize;
            Some(self.base_offset as usize + offset)
        } else {
            None
        }
    }
    pub fn len(&self) -> usize {
        *self.range.end() as usize - *self.range.start() as usize + 1
    }

    /// Iterates over all characters in the atlas
    pub fn iter(&self) -> impl Iterator<Item=char> + '_ {
        self.range.clone().into_iter()
    }
}

fn into_unicode_blocks(blocks: Vec<NamedUnicodeBlock>) -> Vec<UnicodeBlock> {
    let mut base_offset = 0u32;
    let mut result = Vec::with_capacity(blocks.len());

    for block in blocks {
        let range = block.range();
        result.push(UnicodeBlock {
            base_offset,
            range: range.clone(),
        });

        base_offset += u32::try_from(block.len())
            .expect("char will always fit into u32 as all defined blocks are within BMP");
    }
    result
}

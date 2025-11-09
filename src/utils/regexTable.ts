export interface RegexTableRow {
  pattern: string
  replacement: string
}

function detectDelimiter(lines: string[]) {
  for (const line of lines) {
    if (!line.trim()) continue
    if (line.includes('\t')) return '\t'
    if (line.includes(',')) return ','
  }
  return '\t'
}

function splitDelimitedLine(line: string, delimiter: string) {
  const cells: string[] = []
  let current = ''
  let inQuotes = false
  for (let i = 0; i < line.length; i += 1) {
    const char = line[i]
    if (char === '"') {
      const nextChar = line[i + 1]
      if (inQuotes && nextChar === '"') {
        current += '"'
        i += 1
      } else {
        inQuotes = !inQuotes
      }
      continue
    }
    if (char === delimiter && !inQuotes) {
      cells.push(current)
      current = ''
      continue
    }
    current += char
  }
  cells.push(current)
  return cells
}

export function parseRegexTableText(text: string): RegexTableRow[] {
  const sanitized = text.replace(/^\ufeff/, '')
  const lines = sanitized.split(/\r?\n/)
  if (!lines.length) return []
  const delimiter = detectDelimiter(lines)
  const rows: RegexTableRow[] = []
  for (const rawLine of lines) {
    if (!rawLine.trim()) continue
    const line = rawLine.replace(/\r$/, '')
    const cells = splitDelimitedLine(line, delimiter)
    if (!cells.length) continue
    const patternCell = cells[0] ?? ''
    const replacementCell = cells.length > 1 ? cells.slice(1).join(delimiter) : ''
    const normalizedPattern = patternCell.replace(/^\ufeff/, '')
    if (!normalizedPattern) continue
    if (
      rows.length === 0 &&
      normalizedPattern.trim().toLowerCase() === 'pattern' &&
      replacementCell.trim().toLowerCase().startsWith('replacement')
    ) {
      continue
    }
    rows.push({
      pattern: normalizedPattern,
      replacement: replacementCell,
    })
  }
  return rows
}

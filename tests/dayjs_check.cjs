// Formats each case with Day.js and prints those that differ from what PHP's pattern gives. Run by tests/dayjs.rs.
const path = require('node:path')

const root = process.env.DAYJS
const dayjs = require(root)
dayjs.extend(require(path.join(root, 'plugin/advancedFormat')))

const cases = JSON.parse(require('node:fs').readFileSync(0, 'utf8'))
const different = cases.filter(({ moment, format, expected }) => dayjs(moment).format(format) !== expected)
for (const { moment, pattern, format, expected } of different.slice(0, 40)) {
  console.log(`${pattern} -> ${format}: PHP ${expected}, Day.js ${dayjs(moment).format(format)}`)
}
console.log(`${different.length} of ${cases.length} differ (Day.js ${require(path.join(root, 'package.json')).version})`)
process.exit(different.length ? 1 : 0)

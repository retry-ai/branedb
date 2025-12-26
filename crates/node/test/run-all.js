const { execSync } = require('child_process');
const path = require('path');
const fs = require('fs');

const testDir = __dirname;
const tests = fs.readdirSync(testDir)
  .filter(f => f.startsWith('test-') && f.endsWith('.js'))
  .sort();

console.log(`Running ${tests.length} test files...\n`);

let passed = 0;
let failed = 0;

for (const test of tests) {
  const testPath = path.join(testDir, test);
  console.log(`\n${'='.repeat(60)}`);
  console.log(`Running: ${test}`);
  console.log('='.repeat(60));
  
  try {
    execSync(`node ${testPath}`, { 
      stdio: 'inherit',
      cwd: path.join(testDir, '..')
    });
    passed++;
  } catch (e) {
    console.error(`\n❌ FAILED: ${test}`);
    failed++;
  }
}

console.log(`\n${'='.repeat(60)}`);
console.log(`Results: ${passed} passed, ${failed} failed`);
console.log('='.repeat(60));

process.exit(failed > 0 ? 1 : 0);
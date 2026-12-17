// Prints the recording script (t062-perf-console.js) as the address of a bookmark, for phones, which
// have no console to paste it into. Picking the bookmark on the game's page starts recording; picking
// it again shows the report.
//   node tests/perf-bookmark.js > perf-bookmark.txt
const fs = require("fs");
const path = require("path");

const script = fs
  .readFileSync(path.join(__dirname, "t062-perf-console.js"), "utf8")
  .split("\n")
  // Comment lines only make the address longer. No string in the script starts a line with //.
  .filter((line) => line.trim() && !line.trim().startsWith("//"))
  .map((line) => line.trim())
  .join("\n");
process.stdout.write(
  "javascript:" + encodeURIComponent(`if(window.derbyPerf){derbyPerf.show()}else{${script}}void 0`),
);

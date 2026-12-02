// RunCommandNode reports the exit code and fenced stdout to the caller.
let lines = input.split("\n");
if lines.len() < 7 || !lines[2].starts_with("code 0 ·") || lines[4] != "```" || lines[6] != "```" {
    throw input;
}
parse_json(lines[5])

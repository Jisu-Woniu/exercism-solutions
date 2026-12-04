module LogLevels

let message (logLine: string) : string =
    logLine.Substring(logLine.IndexOf(':') + 1).Trim()

let logLevel (logLine: string) : string =
    let start = logLine.IndexOf('[') + 1
    let length = logLine.IndexOf(']') - logLine.IndexOf('[') - 1
    logLine.Substring(start, length).ToLower()

let reformat (logLine: string) : string =
    sprintf "%s (%s)" (message logLine) (logLevel logLine)

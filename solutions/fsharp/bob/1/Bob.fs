module Bob

let response (input: string) : string =
    let shouting (sentence: string) =
        sentence = sentence.ToUpper()
        && sentence <> sentence.ToLower()

    let questioning (sentence: string) = sentence.EndsWith("?")

    let trimmedInput = input.Trim()

    if trimmedInput.Length = 0 then
        "Fine. Be that way!"
    elif questioning trimmedInput && shouting trimmedInput then
        "Calm down, I know what I'm doing!"
    elif questioning trimmedInput then
        "Sure."
    elif shouting trimmedInput then
        "Whoa, chill out!"
    else
        "Whatever."

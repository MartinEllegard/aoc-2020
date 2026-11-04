module Day01.Part1

// Named `solve` rather than `process`: `process` is reserved for future use
// in F# and triggers warning FS0046.
let solve (input: string) : string =
    let seen : bool[] = Array.zeroCreate 2021
    let mutable result = ""
    let mutable found = false
    for line in input.Split('\n') do
        if not found then
            let mutable n = 0
            if System.Int32.TryParse(line.Trim(), &n) && n >= 0 && n <= 2020 then
                if seen.[2020 - n] then
                    result <- string (int64 n * int64 (2020 - n))
                    found <- true
                else
                    seen.[n] <- true
    result

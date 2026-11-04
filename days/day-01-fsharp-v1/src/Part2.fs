module Day01.Part2

let solve (input: string) : string =
    let nums = ResizeArray<int>()
    for line in input.Split('\n') do
        let mutable n = 0
        if System.Int32.TryParse(line.Trim(), &n) && n >= 0 && n <= 2020 then
            nums.Add n
    nums.Sort()
    let mutable result = ""
    let mutable i = 0
    while result = "" && i < nums.Count - 2 do
        let mutable lo = i + 1
        let mutable hi = nums.Count - 1
        while result = "" && lo < hi do
            let sum = nums.[i] + nums.[lo] + nums.[hi]
            if sum = 2020 then
                result <- string (int64 nums.[i] * int64 nums.[lo] * int64 nums.[hi])
            elif sum < 2020 then
                lo <- lo + 1
            else
                hi <- hi - 1
        i <- i + 1
    result

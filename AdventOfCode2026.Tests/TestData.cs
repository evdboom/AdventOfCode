using AdventOfCode.Shared.Testing;

namespace AdventOfCode2026.Tests;

public class TestData : TestDataBase<TestData>
{
    protected override string[] Day01()
    {
        return
        [
            "57",
            "57",
            "55",
            "57",
            "76",
            "78",
            "57",
            "45",
            "43",
            "78",
            "43",
            "76",
            "43",
            "78",
            "57",
            "45",
            "57",
            "76",
            "43",
            "43",
            "76",
        ];
    }

    protected override string[] Day02()
    {
        return _testDataPart switch
        {
            "1_1" => ["obbvb"],
            "1_2" => ["roygbv"],
            "1_3" => ["vbgyor"],
            "1_4" => ["vvvvvv"],
            "2_1" => ["rybryb"],
            "2_2" => ["vrvbvg"],
            "2_3" => ["groovyyoyo"],
            "2_4" => ["roygbvroygbvroygbv"],
            _ => throw new NotImplementedException(),
        };
    }

    protected override string[] Day03()
    {
        return _testDataPart switch
        {
            "1_1" => ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"],
            "1_2" => ["#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#"],
            "2_1" => ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"],
            "2_2" => ["#######", "#######", "#######", "#######", "#######", "#######", "#######"],
            _ => throw new NotImplementedException(),
        };
    }

    protected override string[] Day04()
    {
        return
        [            
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",         
        ];
    }
}

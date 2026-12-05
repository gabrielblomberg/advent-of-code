#include <string>
#include <numeric>
#include <vector>
#include <flat_set>
#include <algorithm>
#include <ranges>
#include <fstream>
#include <iostream>
#include <sstream>

int main()
{
    std::ifstream is{"input.txt", std::ios::in | std::ios::ate};
    if (!is) {
        std::cout << "file not found" << std::endl;
        return 1;
    }

    auto size = is.tellg();
    std::string input(size, '\0');
    is.seekg(0);

    if (!is.read(&input[0], size)) {
        std::cout << "read failed" << std::endl;
        return 1;
    }

    auto stream = std::istringstream{input};
    auto numbers = std::views::istream<int>(stream) | std::ranges::to<std::flat_multiset>();

    auto counts = numbers |
        std::ranges::to<std::flat_set<int>>() |
        std::views::transform([&](int i){ return std::make_tuple(i, numbers.count(i)); }) |
        std::ranges::to<std::vector>();

    std::ranges::sort(counts, [](auto& left, auto& right){ return std::get<1>(left) > std::get<1>(right); });

    auto fit = counts.begin();
    auto part1 = std::get<0>(*fit++) * std::get<0>(*fit++) * std::get<0>(*fit++);

    auto bit = counts.rbegin();
    auto part2 = std::get<0>(*bit++) * std::get<0>(*bit++) * std::get<0>(*bit++);

    std::cout << part1 << ", " << part2 << std::endl;
    return 0;
}

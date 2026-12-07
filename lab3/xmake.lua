add_rules("mode.debug", "mode.release")
set_languages("c++20")

target("lab3")
    set_kind("binary")
    add_files("src/*.cpp")
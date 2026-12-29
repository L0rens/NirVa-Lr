set -g fish_greeting
set -g fish_color_command magenta
set -g fish_color_param magenta
set -g fish_color_quote magenta
set -g fish_color_error brred
set -g fish_color_autosuggestion brblack
set -g fish_color_cwd magenta
function fish_prompt
    set -l last $status
    set_color --bold magenta
    printf '%s' (prompt_pwd --dir-length=1)
    set_color normal
    set_color magenta
    fish_vcs_prompt '  (%s)'
    set_color normal
    if test "$last" -ne 0
        set_color red
        printf '  %s' $last
    else
        set_color magenta
    end
    printf '  ❯ '
    set_color normal
end
function fish_right_prompt
end

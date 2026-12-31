# Counts, for S3293's look: `written`, lines of running code that write /karo out; `callers`, calls of the checkout resolver.
cd "$(git rev-parse --show-toplevel)" || exit 1
case ${1:-} in
  written)
    n=$(git ls-files 'rust/*.rs' 'scripts/*' | grep -v -e '/tests' -e '/fixtures' -e 'suite_tools/messages/worst.rs' -e '/close_out_dry/' -e '/case_tables/' -e '\.md$' |
      xargs awk 'FNR==1{t=0} /^#\[cfg\(test\)\]/{t=1} !t && !/^[[:space:]]*(\/\/|#)/ && /(["` ]|:-|\^)\/karo([\/"`}?) ]|$)/{n++} END{print n+0}' |
      awk '{s+=$1} END{print s}')
    echo "written: $n" ;;
  callers)
    n=$(git grep -c 'layout::checkout(' -- 'rust/*/src/*.rs' ':!*test*' | awk -F: '{s+=$NF} END{print s+0}')
    echo "callers: $n" ;;
  *) exit 1 ;;
esac

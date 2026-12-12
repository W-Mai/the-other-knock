#!/bin/sh
# Four short gameplay excerpts for GitHub's inline player.
set -eu
cd "$(dirname "$0")/.."
ffmpeg -hide_banner -loglevel error -y -i media/trailer.mp4 -filter_complex '
[0:v]split=4[a][b][c][d];
[a]trim=start=1.24:end=3.35,setpts=PTS-STARTPTS[k];
[b]trim=start=7.73:end=10.14,setpts=PTS-STARTPTS[h];
[c]trim=start=15.05:end=17.55,setpts=PTS-STARTPTS[s];
[d]trim=start=26.80:end=28.68,setpts=PTS-STARTPTS[g];
[k][h][s][g]concat=n=4:v=1:a=0,fps=12,scale=672:378:flags=lanczos,split[u][p];
[p]palettegen=max_colors=192:stats_mode=diff[pal];
[u][pal]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle[out]
' -map '[out]' -an -loop 0 media/preview.gif

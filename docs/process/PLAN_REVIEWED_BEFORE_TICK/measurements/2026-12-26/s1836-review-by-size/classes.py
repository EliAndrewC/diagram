# S1836: the class of each block, given before its size was looked at: S serious, E edge case (or a part left out), P paperwork alone.
S="3 4 5 6 11 16 19 41 43 48 49 50 51 55 59 61 69 70 75 77 78 82 84 85 89 91 100 104 115 116 124 127 133 134 140 151 153 160 161 162 163 164 165 170 174 175 178 182 201 204 209 215 222 226 228 229 230 235 249 252 256 257"
P="0 8 10 26 28 30 36 39 42 46 54 63 64 65 67 72 79 94 95 96 97 98 99 101 102 112 117 119 125 126 131 135 136 137 138 143 144 154 158 159 168 179 180 194 200 203 206 208 216 218 227 234 237 247 248 255"
CLASS={i:'E' for i in range(259)}
CLASS.update({int(i):'S' for i in S.split()}); CLASS.update({int(i):'P' for i in P.split()})

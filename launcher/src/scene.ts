// Original alpine night illustration for the Play view.
function stars(): string {
  let seed = 4127
  const next = () => {
    seed = (seed * 16807) % 2147483647
    return (seed - 1) / 2147483646
  }
  return Array.from({ length: 175 }, () => {
    const x = Math.round(next() * 1440)
    const y = Math.round(next() * 312)
    const r = (0.45 + next() * 1.35).toFixed(2)
    const opacity = (0.25 + next() * 0.65).toFixed(2)
    return `<circle cx="${x}" cy="${y}" r="${r}" opacity="${opacity}"/>`
  }).join('')
}

export function scene(): string {
  return `<div class="scene aurora-scene" aria-hidden="true">
    <svg viewBox="0 0 1440 620" preserveAspectRatio="xMidYMax slice" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="ld-sky" x2="0" y2="1"><stop stop-color="#0a142b"/><stop offset=".55" stop-color="#173c54"/><stop offset="1" stop-color="#427979"/></linearGradient>
        <radialGradient id="ld-glow"><stop stop-color="#80ffe1" stop-opacity=".53"/><stop offset="1" stop-color="#49a5ce" stop-opacity="0"/></radialGradient>
        <linearGradient id="ld-veil" x2=".15" y2="1"><stop stop-color="#6fffd0" stop-opacity="0"/><stop offset=".55" stop-color="#53f9c0" stop-opacity=".42"/><stop offset="1" stop-color="#43c0ee" stop-opacity="0"/></linearGradient>
        <linearGradient id="ld-water" x2="0" y2="1"><stop stop-color="#285d6b"/><stop offset=".42" stop-color="#17384e"/><stop offset="1" stop-color="#0a172c"/></linearGradient>
        <linearGradient id="ld-peak" x2=".75" y2="1"><stop stop-color="#8ac7c8"/><stop offset=".35" stop-color="#41677b"/><stop offset="1" stop-color="#152c44"/></linearGradient>
        <radialGradient id="ld-moon"><stop stop-color="#d9fff0"/><stop offset=".8" stop-color="#83d9d0"/><stop offset="1" stop-color="#5eafb8"/></radialGradient>
      </defs>
      <path fill="url(#ld-sky)" d="M0 0H1440V620H0Z"/>
      <ellipse cx="900" cy="267" rx="570" ry="245" fill="url(#ld-glow)"/>
      <g class="ld-stars" fill="#d6f9ff">${stars()}</g>
      <g class="ld-aurora">
        <path fill="url(#ld-veil)" d="M-120 210C100 136 215 230 408 152S719 74 922 125 1213 146 1550 42V245C1270 278 1134 221 925 203S633 178 427 237 115 221-120 296Z"/>
        <path fill="url(#ld-veil)" opacity=".66" d="M-110 125C132 99 276 198 455 128S739 62 936 109 1252 95 1550 25V146C1240 193 1118 183 916 161S652 139 447 187 101 172-110 230Z"/>
      </g>
      <g class="ld-moon">
        <circle cx="932" cy="218" r="77" fill="url(#ld-moon)" opacity=".92"/>
        <circle cx="932" cy="218" r="87" fill="none" stroke="#95f1dc" stroke-opacity=".45"/>
        <circle cx="932" cy="218" r="98" fill="none" stroke="#95f1dc" stroke-opacity=".21" stroke-dasharray="2 7"/>
        <path d="M843 218h-12m202 0h-12M932 120v-9" stroke="#b1f8e7" stroke-opacity=".65"/>
      </g>
      <path fill="#34596c" d="M0 372 65 349 120 359 197 312 248 336 322 292 393 329 459 309 535 348 611 298 676 333 744 291 821 316 899 286 964 313 1031 279 1109 322 1191 287 1260 310 1335 275 1440 315V459H0Z"/>
      <path fill="url(#ld-peak)" d="M0 397 94 367 168 381 272 324 335 351 423 260 471 304 523 288 601 354 674 317 743 350 817 303 890 346 974 293 1047 328 1132 246 1192 304 1269 272 1350 335 1440 308V460H0Z"/>
      <g fill="#a1d1d1" opacity=".62">
        <path d="m423 260-63 73 54-35 22 13 17-6Z"/><path d="m1132 246-60 61 56-30 23 16 20 1Z"/>
        <path d="m1269 272-47 44 40-20 19 9 14-7Z"/><path d="m523 288-39 38 34-16 25 14Z"/>
      </g>
      <g fill="none" stroke="#91d8d2" stroke-opacity=".21" stroke-width="1.2">
        <path d="m423 272 22 68-47 48m734-128 24 73-34 47m147-95 21 59 51 39"/>
        <path d="m272 332 32 39-41 37m410-82 31 45-28 31m299-102 26 48-43 51"/>
        <path d="M0 406c183-35 233-5 354-32s205 9 333 20 217-34 346-29 236 17 407-30"/>
        <path d="M0 418c183-34 233-4 354-31s205 9 333 20 217-34 346-29 236 17 407-30"/>
      </g>
      <path fill="#112b40" d="M0 392c110-17 175 4 263 12s142-23 238-16 157 30 258 21 173-32 260-23 204 27 299 10 122-20 222-10v73H0Z"/>
      <path fill="url(#ld-water)" d="M0 423H1440V620H0Z"/>
      <path d="M0 424H1440" stroke="#8cddce" stroke-opacity=".65"/>
      <g class="ld-reflections" fill="none" stroke="#7de0cf" stroke-linecap="round">
        <path d="M862 435h135m-163 9h187m-167 10h142m-171 12h210m-170 12h121m-172 15h217m-173 17h149m-190 18h224m-177 21h144m-192 24h235" stroke-opacity=".46" stroke-width="2"/>
        <path d="M170 446h91m-146 19h143m62 29h66m-292 31h169m825-76h90m-31 26h133m-121 40h162m-9 36h83" stroke-opacity=".25"/>
      </g>
      <path fill="#091a2c" d="M0 409c65 16 100 31 154 40s102 23 157 46L0 520Zm1440-8c-76 16-107 39-156 50s-104 29-155 51l311 17Z"/>
      <g fill="#0a1b2c">
        ${Array.from({ length: 25 }, (_, i) => {
          const x = i < 13 ? i * 13 : 1254 + (i - 13) * 17
          const y = i < 13 ? 425 + i * 2 : 466 - (i - 13) * 4
          const h = 17 + ((i * 19) % 29)
          return `<path d="M${x} ${y-h}l-9 ${h*.75}h5l-7 ${h*.25}h22l-7 -${h*.25}h5Z"/>`
        }).join('')}
      </g>
    </svg>
  </div>`
}

# Go API — source (0.12.9)

[한국어 (default)](go.md) · **English**

[API guide](README.en.md) · [Component guides](../components.en.md)

Generated public declarations and original source comments. Code, symbols and original comments are identical across language editions. See the API guide for component defaults, errors and event semantics. Inherited/trait APIs from external frameworks are documented by those frameworks.

Platform APIs depend on generated build constraints; declarations below reflect the documentation host. See [platform availability](../ui-facade.en.md).

## Functions and constants

```go
package tuivory // import "github.com/leechis7/tuivory/go"

Package tuivory provides reusable TUI components and styles through one import.
Component models and renderers manage internal interaction and presentation.
Hosts compose screens and supply scope order, global keys, data and actions.
New creates a Styler for existing widgets; shared components also accept the
candidate palette. Hosts retain terminal lifecycle and business I/O.

CONSTANTS

const (
	Canvas          = style.Canvas
	Panel           = style.Panel
	Field           = style.Field
	Footer          = style.Footer
	Editor          = style.Editor
	Body            = style.Body
	Hint            = style.Hint
	Accent          = style.Accent
	Warning         = style.Warning
	SyntaxKeyword   = style.SyntaxKeyword
	SyntaxFunction  = style.SyntaxFunction
	SyntaxType      = style.SyntaxType
	SyntaxString    = style.SyntaxString
	SyntaxNumber    = style.SyntaxNumber
	SyntaxComment   = style.SyntaxComment
	SyntaxParameter = style.SyntaxParameter
	TokenFormat     = tokens.Format
)
const AlignBottom = compatui.AlignBottom
const AlignCenter = compatui.AlignCenter
const AlignLeft = compatui.AlignLeft
const AlignRight = compatui.AlignRight
const AlignTop = compatui.AlignTop
const AttrBlink = compatterminal.AttrBlink
const AttrBold = compatterminal.AttrBold
const AttrDim = compatterminal.AttrDim
const AttrInvalid = compatterminal.AttrInvalid
const AttrItalic = compatterminal.AttrItalic
const AttrNone = compatterminal.AttrNone
const AttrReverse = compatterminal.AttrReverse
const AttrStrikeThrough = compatterminal.AttrStrikeThrough
const AttrUnderline = compatterminal.AttrUnderline
const AutocompletedClick = compatui.AutocompletedClick
const AutocompletedEnter = compatui.AutocompletedEnter
const AutocompletedNavigate = compatui.AutocompletedNavigate
const AutocompletedTab = compatui.AutocompletedTab
const BlockDarkShade = compatui.BlockDarkShade
const BlockFullBlock = compatui.BlockFullBlock
const BlockLeftFiveEighthsBlock = compatui.BlockLeftFiveEighthsBlock
const BlockLeftHalfBlock = compatui.BlockLeftHalfBlock
const BlockLeftOneEighthBlock = compatui.BlockLeftOneEighthBlock
const BlockLeftOneQuarterBlock = compatui.BlockLeftOneQuarterBlock
const BlockLeftSevenEighthsBlock = compatui.BlockLeftSevenEighthsBlock
const BlockLeftThreeEighthsBlock = compatui.BlockLeftThreeEighthsBlock
const BlockLeftThreeQuartersBlock = compatui.BlockLeftThreeQuartersBlock
const BlockLightShade = compatui.BlockLightShade
const BlockLowerFiveEighthsBlock = compatui.BlockLowerFiveEighthsBlock
const BlockLowerHalfBlock = compatui.BlockLowerHalfBlock
const BlockLowerOneEighthBlock = compatui.BlockLowerOneEighthBlock
const BlockLowerOneQuarterBlock = compatui.BlockLowerOneQuarterBlock
const BlockLowerSevenEighthsBlock = compatui.BlockLowerSevenEighthsBlock
const BlockLowerThreeEighthsBlock = compatui.BlockLowerThreeEighthsBlock
const BlockLowerThreeQuartersBlock = compatui.BlockLowerThreeQuartersBlock
const BlockMediumShade = compatui.BlockMediumShade
const BlockQuadrantLowerLeft = compatui.BlockQuadrantLowerLeft
const BlockQuadrantLowerRight = compatui.BlockQuadrantLowerRight
const BlockQuadrantUpperLeft = compatui.BlockQuadrantUpperLeft
const BlockQuadrantUpperLeftAndLowerLeftAndLowerRight = compatui.BlockQuadrantUpperLeftAndLowerLeftAndLowerRight
const BlockQuadrantUpperLeftAndLowerRight = compatui.BlockQuadrantUpperLeftAndLowerRight
const BlockQuadrantUpperLeftAndUpperRightAndLowerLeft = compatui.BlockQuadrantUpperLeftAndUpperRightAndLowerLeft
const BlockQuadrantUpperLeftAndUpperRightAndLowerRight = compatui.BlockQuadrantUpperLeftAndUpperRightAndLowerRight
const BlockQuadrantUpperRight = compatui.BlockQuadrantUpperRight
const BlockQuadrantUpperRightAndLowerLeft = compatui.BlockQuadrantUpperRightAndLowerLeft
const BlockQuadrantUpperRightAndLowerLeftAndLowerRight = compatui.BlockQuadrantUpperRightAndLowerLeftAndLowerRight
const BlockRightHalfBlock = compatui.BlockRightHalfBlock
const BlockRightOneEighthBlock = compatui.BlockRightOneEighthBlock
const BlockUpperHalfBlock = compatui.BlockUpperHalfBlock
const BlockUpperOneEighthBlock = compatui.BlockUpperOneEighthBlock
const BoxDrawingsDoubleDownAndHorizontal = compatui.BoxDrawingsDoubleDownAndHorizontal
const BoxDrawingsDoubleDownAndLeft = compatui.BoxDrawingsDoubleDownAndLeft
const BoxDrawingsDoubleDownAndRight = compatui.BoxDrawingsDoubleDownAndRight
const BoxDrawingsDoubleHorizontal = compatui.BoxDrawingsDoubleHorizontal
const BoxDrawingsDoubleUpAndHorizontal = compatui.BoxDrawingsDoubleUpAndHorizontal
const BoxDrawingsDoubleUpAndLeft = compatui.BoxDrawingsDoubleUpAndLeft
const BoxDrawingsDoubleUpAndRight = compatui.BoxDrawingsDoubleUpAndRight
const BoxDrawingsDoubleVertical = compatui.BoxDrawingsDoubleVertical
const BoxDrawingsDoubleVerticalAndHorizontal = compatui.BoxDrawingsDoubleVerticalAndHorizontal
const BoxDrawingsDoubleVerticalAndLeft = compatui.BoxDrawingsDoubleVerticalAndLeft
const BoxDrawingsDoubleVerticalAndRight = compatui.BoxDrawingsDoubleVerticalAndRight
const BoxDrawingsDownDoubleAndHorizontalSingle = compatui.BoxDrawingsDownDoubleAndHorizontalSingle
const BoxDrawingsDownDoubleAndLeftSingle = compatui.BoxDrawingsDownDoubleAndLeftSingle
const BoxDrawingsDownDoubleAndRightSingle = compatui.BoxDrawingsDownDoubleAndRightSingle
const BoxDrawingsDownHeavyAndHorizontalLight = compatui.BoxDrawingsDownHeavyAndHorizontalLight
const BoxDrawingsDownHeavyAndLeftLight = compatui.BoxDrawingsDownHeavyAndLeftLight
const BoxDrawingsDownHeavyAndLeftUpLight = compatui.BoxDrawingsDownHeavyAndLeftUpLight
const BoxDrawingsDownHeavyAndRightLight = compatui.BoxDrawingsDownHeavyAndRightLight
const BoxDrawingsDownHeavyAndRightUpLight = compatui.BoxDrawingsDownHeavyAndRightUpLight
const BoxDrawingsDownHeavyAndUpHorizontalLight = compatui.BoxDrawingsDownHeavyAndUpHorizontalLight
const BoxDrawingsDownLightAndHorizontalHeavy = compatui.BoxDrawingsDownLightAndHorizontalHeavy
const BoxDrawingsDownLightAndLeftHeavy = compatui.BoxDrawingsDownLightAndLeftHeavy
const BoxDrawingsDownLightAndLeftUpHeavy = compatui.BoxDrawingsDownLightAndLeftUpHeavy
const BoxDrawingsDownLightAndRightHeavy = compatui.BoxDrawingsDownLightAndRightHeavy
const BoxDrawingsDownLightAndRightUpHeavy = compatui.BoxDrawingsDownLightAndRightUpHeavy
const BoxDrawingsDownLightAndUpHorizontalHeavy = compatui.BoxDrawingsDownLightAndUpHorizontalHeavy
const BoxDrawingsDownSingleAndHorizontalDouble = compatui.BoxDrawingsDownSingleAndHorizontalDouble
const BoxDrawingsDownSingleAndLeftDouble = compatui.BoxDrawingsDownSingleAndLeftDouble
const BoxDrawingsDownSingleAndRightDouble = compatui.BoxDrawingsDownSingleAndRightDouble
const BoxDrawingsHeavyDoubleDashHorizontal = compatui.BoxDrawingsHeavyDoubleDashHorizontal
const BoxDrawingsHeavyDoubleDashVertical = compatui.BoxDrawingsHeavyDoubleDashVertical
const BoxDrawingsHeavyDown = compatui.BoxDrawingsHeavyDown
const BoxDrawingsHeavyDownAndHorizontal = compatui.BoxDrawingsHeavyDownAndHorizontal
const BoxDrawingsHeavyDownAndLeft = compatui.BoxDrawingsHeavyDownAndLeft
const BoxDrawingsHeavyDownAndRight = compatui.BoxDrawingsHeavyDownAndRight
const BoxDrawingsHeavyHorizontal = compatui.BoxDrawingsHeavyHorizontal
const BoxDrawingsHeavyLeft = compatui.BoxDrawingsHeavyLeft
const BoxDrawingsHeavyLeftAndLightRight = compatui.BoxDrawingsHeavyLeftAndLightRight
const BoxDrawingsHeavyQuadrupleDashHorizontal = compatui.BoxDrawingsHeavyQuadrupleDashHorizontal
const BoxDrawingsHeavyQuadrupleDashVertical = compatui.BoxDrawingsHeavyQuadrupleDashVertical
const BoxDrawingsHeavyRight = compatui.BoxDrawingsHeavyRight
const BoxDrawingsHeavyTripleDashHorizontal = compatui.BoxDrawingsHeavyTripleDashHorizontal
const BoxDrawingsHeavyTripleDashVertical = compatui.BoxDrawingsHeavyTripleDashVertical
const BoxDrawingsHeavyUp = compatui.BoxDrawingsHeavyUp
const BoxDrawingsHeavyUpAndHorizontal = compatui.BoxDrawingsHeavyUpAndHorizontal
const BoxDrawingsHeavyUpAndLeft = compatui.BoxDrawingsHeavyUpAndLeft
const BoxDrawingsHeavyUpAndLightDown = compatui.BoxDrawingsHeavyUpAndLightDown
const BoxDrawingsHeavyUpAndRight = compatui.BoxDrawingsHeavyUpAndRight
const BoxDrawingsHeavyVertical = compatui.BoxDrawingsHeavyVertical
const BoxDrawingsHeavyVerticalAndHorizontal = compatui.BoxDrawingsHeavyVerticalAndHorizontal
const BoxDrawingsHeavyVerticalAndLeft = compatui.BoxDrawingsHeavyVerticalAndLeft
const BoxDrawingsHeavyVerticalAndRight = compatui.BoxDrawingsHeavyVerticalAndRight
const BoxDrawingsLeftDownHeavyAndRightUpLight = compatui.BoxDrawingsLeftDownHeavyAndRightUpLight
const BoxDrawingsLeftHeavyAndRightDownLight = compatui.BoxDrawingsLeftHeavyAndRightDownLight
const BoxDrawingsLeftHeavyAndRightUpLight = compatui.BoxDrawingsLeftHeavyAndRightUpLight
const BoxDrawingsLeftHeavyAndRightVerticalLight = compatui.BoxDrawingsLeftHeavyAndRightVerticalLight
const BoxDrawingsLeftLightAndRightDownHeavy = compatui.BoxDrawingsLeftLightAndRightDownHeavy
const BoxDrawingsLeftLightAndRightUpHeavy = compatui.BoxDrawingsLeftLightAndRightUpHeavy
const BoxDrawingsLeftLightAndRightVerticalHeavy = compatui.BoxDrawingsLeftLightAndRightVerticalHeavy
const BoxDrawingsLeftUpHeavyAndRightDownLight = compatui.BoxDrawingsLeftUpHeavyAndRightDownLight
const BoxDrawingsLightArcDownAndLeft = compatui.BoxDrawingsLightArcDownAndLeft
const BoxDrawingsLightArcDownAndRight = compatui.BoxDrawingsLightArcDownAndRight
const BoxDrawingsLightArcUpAndLeft = compatui.BoxDrawingsLightArcUpAndLeft
const BoxDrawingsLightArcUpAndRight = compatui.BoxDrawingsLightArcUpAndRight
const BoxDrawingsLightDiagonalCross = compatui.BoxDrawingsLightDiagonalCross
const BoxDrawingsLightDiagonalUpperLeftToLowerRight = compatui.BoxDrawingsLightDiagonalUpperLeftToLowerRight
const BoxDrawingsLightDiagonalUpperRightToLowerLeft = compatui.BoxDrawingsLightDiagonalUpperRightToLowerLeft
const BoxDrawingsLightDoubleDashHorizontal = compatui.BoxDrawingsLightDoubleDashHorizontal
const BoxDrawingsLightDoubleDashVertical = compatui.BoxDrawingsLightDoubleDashVertical
const BoxDrawingsLightDown = compatui.BoxDrawingsLightDown
const BoxDrawingsLightDownAndHorizontal = compatui.BoxDrawingsLightDownAndHorizontal
const BoxDrawingsLightDownAndLeft = compatui.BoxDrawingsLightDownAndLeft
const BoxDrawingsLightDownAndRight = compatui.BoxDrawingsLightDownAndRight
const BoxDrawingsLightHorizontal = compatui.BoxDrawingsLightHorizontal
const BoxDrawingsLightLeft = compatui.BoxDrawingsLightLeft
const BoxDrawingsLightLeftAndHeavyRight = compatui.BoxDrawingsLightLeftAndHeavyRight
const BoxDrawingsLightQuadrupleDashHorizontal = compatui.BoxDrawingsLightQuadrupleDashHorizontal
const BoxDrawingsLightQuadrupleDashVertical = compatui.BoxDrawingsLightQuadrupleDashVertical
const BoxDrawingsLightRight = compatui.BoxDrawingsLightRight
const BoxDrawingsLightTripleDashHorizontal = compatui.BoxDrawingsLightTripleDashHorizontal
const BoxDrawingsLightTripleDashVertical = compatui.BoxDrawingsLightTripleDashVertical
const BoxDrawingsLightUp = compatui.BoxDrawingsLightUp
const BoxDrawingsLightUpAndHeavyDown = compatui.BoxDrawingsLightUpAndHeavyDown
const BoxDrawingsLightUpAndHorizontal = compatui.BoxDrawingsLightUpAndHorizontal
const BoxDrawingsLightUpAndLeft = compatui.BoxDrawingsLightUpAndLeft
const BoxDrawingsLightUpAndRight = compatui.BoxDrawingsLightUpAndRight
const BoxDrawingsLightVertical = compatui.BoxDrawingsLightVertical
const BoxDrawingsLightVerticalAndHorizontal = compatui.BoxDrawingsLightVerticalAndHorizontal
const BoxDrawingsLightVerticalAndLeft = compatui.BoxDrawingsLightVerticalAndLeft
const BoxDrawingsLightVerticalAndRight = compatui.BoxDrawingsLightVerticalAndRight
const BoxDrawingsRightDownHeavyAndLeftUpLight = compatui.BoxDrawingsRightDownHeavyAndLeftUpLight
const BoxDrawingsRightHeavyAndLeftDownLight = compatui.BoxDrawingsRightHeavyAndLeftDownLight
const BoxDrawingsRightHeavyAndLeftUpLight = compatui.BoxDrawingsRightHeavyAndLeftUpLight
const BoxDrawingsRightHeavyAndLeftVerticalLight = compatui.BoxDrawingsRightHeavyAndLeftVerticalLight
const BoxDrawingsRightLightAndLeftDownHeavy = compatui.BoxDrawingsRightLightAndLeftDownHeavy
const BoxDrawingsRightLightAndLeftUpHeavy = compatui.BoxDrawingsRightLightAndLeftUpHeavy
const BoxDrawingsRightLightAndLeftVerticalHeavy = compatui.BoxDrawingsRightLightAndLeftVerticalHeavy
const BoxDrawingsRightUpHeavyAndLeftDownLight = compatui.BoxDrawingsRightUpHeavyAndLeftDownLight
const BoxDrawingsUpDoubleAndHorizontalSingle = compatui.BoxDrawingsUpDoubleAndHorizontalSingle
const BoxDrawingsUpDoubleAndLeftSingle = compatui.BoxDrawingsUpDoubleAndLeftSingle
const BoxDrawingsUpDoubleAndRightSingle = compatui.BoxDrawingsUpDoubleAndRightSingle
const BoxDrawingsUpHeavyAndDownHorizontalLight = compatui.BoxDrawingsUpHeavyAndDownHorizontalLight
const BoxDrawingsUpHeavyAndHorizontalLight = compatui.BoxDrawingsUpHeavyAndHorizontalLight
const BoxDrawingsUpHeavyAndLeftDownLight = compatui.BoxDrawingsUpHeavyAndLeftDownLight
const BoxDrawingsUpHeavyAndLeftLight = compatui.BoxDrawingsUpHeavyAndLeftLight
const BoxDrawingsUpHeavyAndRightDownLight = compatui.BoxDrawingsUpHeavyAndRightDownLight
const BoxDrawingsUpHeavyAndRightLight = compatui.BoxDrawingsUpHeavyAndRightLight
const BoxDrawingsUpLightAndDownHorizontalHeavy = compatui.BoxDrawingsUpLightAndDownHorizontalHeavy
const BoxDrawingsUpLightAndHorizontalHeavy = compatui.BoxDrawingsUpLightAndHorizontalHeavy
const BoxDrawingsUpLightAndLeftDownHeavy = compatui.BoxDrawingsUpLightAndLeftDownHeavy
const BoxDrawingsUpLightAndLeftHeavy = compatui.BoxDrawingsUpLightAndLeftHeavy
const BoxDrawingsUpLightAndRightDownHeavy = compatui.BoxDrawingsUpLightAndRightDownHeavy
const BoxDrawingsUpLightAndRightHeavy = compatui.BoxDrawingsUpLightAndRightHeavy
const BoxDrawingsUpSingleAndHorizontalDouble = compatui.BoxDrawingsUpSingleAndHorizontalDouble
const BoxDrawingsUpSingleAndLeftDouble = compatui.BoxDrawingsUpSingleAndLeftDouble
const BoxDrawingsUpSingleAndRightDouble = compatui.BoxDrawingsUpSingleAndRightDouble
const BoxDrawingsVerticalDoubleAndHorizontalSingle = compatui.BoxDrawingsVerticalDoubleAndHorizontalSingle
const BoxDrawingsVerticalDoubleAndLeftSingle = compatui.BoxDrawingsVerticalDoubleAndLeftSingle
const BoxDrawingsVerticalDoubleAndRightSingle = compatui.BoxDrawingsVerticalDoubleAndRightSingle
const BoxDrawingsVerticalHeavyAndHorizontalLight = compatui.BoxDrawingsVerticalHeavyAndHorizontalLight
const BoxDrawingsVerticalHeavyAndLeftLight = compatui.BoxDrawingsVerticalHeavyAndLeftLight
const BoxDrawingsVerticalHeavyAndRightLight = compatui.BoxDrawingsVerticalHeavyAndRightLight
const BoxDrawingsVerticalLightAndHorizontalHeavy = compatui.BoxDrawingsVerticalLightAndHorizontalHeavy
const BoxDrawingsVerticalLightAndLeftHeavy = compatui.BoxDrawingsVerticalLightAndLeftHeavy
const BoxDrawingsVerticalLightAndRightHeavy = compatui.BoxDrawingsVerticalLightAndRightHeavy
const BoxDrawingsVerticalSingleAndHorizontalDouble = compatui.BoxDrawingsVerticalSingleAndHorizontalDouble
const BoxDrawingsVerticalSingleAndLeftDouble = compatui.BoxDrawingsVerticalSingleAndLeftDouble
const BoxDrawingsVerticalSingleAndRightDouble = compatui.BoxDrawingsVerticalSingleAndRightDouble
const Button1 = compatterminal.Button1
const Button2 = compatterminal.Button2
const Button3 = compatterminal.Button3
const Button4 = compatterminal.Button4
const Button5 = compatterminal.Button5
const Button6 = compatterminal.Button6
const Button7 = compatterminal.Button7
const Button8 = compatterminal.Button8
const ButtonMiddle = compatterminal.ButtonMiddle
const ButtonNone = compatterminal.ButtonNone
const ButtonPrimary = compatterminal.ButtonPrimary
const ButtonSecondary = compatterminal.ButtonSecondary
const Color100 = compatterminal.Color100
const Color101 = compatterminal.Color101
const Color102 = compatterminal.Color102
const Color103 = compatterminal.Color103
const Color104 = compatterminal.Color104
const Color105 = compatterminal.Color105
const Color106 = compatterminal.Color106
const Color107 = compatterminal.Color107
const Color108 = compatterminal.Color108
const Color109 = compatterminal.Color109
const Color110 = compatterminal.Color110
const Color111 = compatterminal.Color111
const Color112 = compatterminal.Color112
const Color113 = compatterminal.Color113
const Color114 = compatterminal.Color114
const Color115 = compatterminal.Color115
const Color116 = compatterminal.Color116
const Color117 = compatterminal.Color117
const Color118 = compatterminal.Color118
const Color119 = compatterminal.Color119
const Color120 = compatterminal.Color120
const Color121 = compatterminal.Color121
const Color122 = compatterminal.Color122
const Color123 = compatterminal.Color123
const Color124 = compatterminal.Color124
const Color125 = compatterminal.Color125
const Color126 = compatterminal.Color126
const Color127 = compatterminal.Color127
const Color128 = compatterminal.Color128
const Color129 = compatterminal.Color129
const Color130 = compatterminal.Color130
const Color131 = compatterminal.Color131
const Color132 = compatterminal.Color132
const Color133 = compatterminal.Color133
const Color134 = compatterminal.Color134
const Color135 = compatterminal.Color135
const Color136 = compatterminal.Color136
const Color137 = compatterminal.Color137
const Color138 = compatterminal.Color138
const Color139 = compatterminal.Color139
const Color140 = compatterminal.Color140
const Color141 = compatterminal.Color141
const Color142 = compatterminal.Color142
const Color143 = compatterminal.Color143
const Color144 = compatterminal.Color144
const Color145 = compatterminal.Color145
const Color146 = compatterminal.Color146
const Color147 = compatterminal.Color147
const Color148 = compatterminal.Color148
const Color149 = compatterminal.Color149
const Color150 = compatterminal.Color150
const Color151 = compatterminal.Color151
const Color152 = compatterminal.Color152
const Color153 = compatterminal.Color153
const Color154 = compatterminal.Color154
const Color155 = compatterminal.Color155
const Color156 = compatterminal.Color156
const Color157 = compatterminal.Color157
const Color158 = compatterminal.Color158
const Color159 = compatterminal.Color159
const Color16 = compatterminal.Color16
const Color160 = compatterminal.Color160
const Color161 = compatterminal.Color161
const Color162 = compatterminal.Color162
const Color163 = compatterminal.Color163
const Color164 = compatterminal.Color164
const Color165 = compatterminal.Color165
const Color166 = compatterminal.Color166
const Color167 = compatterminal.Color167
const Color168 = compatterminal.Color168
const Color169 = compatterminal.Color169
const Color17 = compatterminal.Color17
const Color170 = compatterminal.Color170
const Color171 = compatterminal.Color171
const Color172 = compatterminal.Color172
const Color173 = compatterminal.Color173
const Color174 = compatterminal.Color174
const Color175 = compatterminal.Color175
const Color176 = compatterminal.Color176
const Color177 = compatterminal.Color177
const Color178 = compatterminal.Color178
const Color179 = compatterminal.Color179
const Color18 = compatterminal.Color18
const Color180 = compatterminal.Color180
const Color181 = compatterminal.Color181
const Color182 = compatterminal.Color182
const Color183 = compatterminal.Color183
const Color184 = compatterminal.Color184
const Color185 = compatterminal.Color185
const Color186 = compatterminal.Color186
const Color187 = compatterminal.Color187
const Color188 = compatterminal.Color188
const Color189 = compatterminal.Color189
const Color19 = compatterminal.Color19
const Color190 = compatterminal.Color190
const Color191 = compatterminal.Color191
const Color192 = compatterminal.Color192
const Color193 = compatterminal.Color193
const Color194 = compatterminal.Color194
const Color195 = compatterminal.Color195
const Color196 = compatterminal.Color196
const Color197 = compatterminal.Color197
const Color198 = compatterminal.Color198
const Color199 = compatterminal.Color199
const Color20 = compatterminal.Color20
const Color200 = compatterminal.Color200
const Color201 = compatterminal.Color201
const Color202 = compatterminal.Color202
const Color203 = compatterminal.Color203
const Color204 = compatterminal.Color204
const Color205 = compatterminal.Color205
const Color206 = compatterminal.Color206
const Color207 = compatterminal.Color207
const Color208 = compatterminal.Color208
const Color209 = compatterminal.Color209
const Color21 = compatterminal.Color21
const Color210 = compatterminal.Color210
const Color211 = compatterminal.Color211
const Color212 = compatterminal.Color212
const Color213 = compatterminal.Color213
const Color214 = compatterminal.Color214
const Color215 = compatterminal.Color215
const Color216 = compatterminal.Color216
const Color217 = compatterminal.Color217
const Color218 = compatterminal.Color218
const Color219 = compatterminal.Color219
const Color22 = compatterminal.Color22
const Color220 = compatterminal.Color220
const Color221 = compatterminal.Color221
const Color222 = compatterminal.Color222
const Color223 = compatterminal.Color223
const Color224 = compatterminal.Color224
const Color225 = compatterminal.Color225
const Color226 = compatterminal.Color226
const Color227 = compatterminal.Color227
const Color228 = compatterminal.Color228
const Color229 = compatterminal.Color229
const Color23 = compatterminal.Color23
const Color230 = compatterminal.Color230
const Color231 = compatterminal.Color231
const Color232 = compatterminal.Color232
const Color233 = compatterminal.Color233
const Color234 = compatterminal.Color234
const Color235 = compatterminal.Color235
const Color236 = compatterminal.Color236
const Color237 = compatterminal.Color237
const Color238 = compatterminal.Color238
const Color239 = compatterminal.Color239
const Color24 = compatterminal.Color24
const Color240 = compatterminal.Color240
const Color241 = compatterminal.Color241
const Color242 = compatterminal.Color242
const Color243 = compatterminal.Color243
const Color244 = compatterminal.Color244
const Color245 = compatterminal.Color245
const Color246 = compatterminal.Color246
const Color247 = compatterminal.Color247
const Color248 = compatterminal.Color248
const Color249 = compatterminal.Color249
const Color25 = compatterminal.Color25
const Color250 = compatterminal.Color250
const Color251 = compatterminal.Color251
const Color252 = compatterminal.Color252
const Color253 = compatterminal.Color253
const Color254 = compatterminal.Color254
const Color255 = compatterminal.Color255
const Color26 = compatterminal.Color26
const Color27 = compatterminal.Color27
const Color28 = compatterminal.Color28
const Color29 = compatterminal.Color29
const Color30 = compatterminal.Color30
const Color31 = compatterminal.Color31
const Color32 = compatterminal.Color32
const Color33 = compatterminal.Color33
const Color34 = compatterminal.Color34
const Color35 = compatterminal.Color35
const Color36 = compatterminal.Color36
const Color37 = compatterminal.Color37
const Color38 = compatterminal.Color38
const Color39 = compatterminal.Color39
const Color40 = compatterminal.Color40
const Color41 = compatterminal.Color41
const Color42 = compatterminal.Color42
const Color43 = compatterminal.Color43
const Color44 = compatterminal.Color44
const Color45 = compatterminal.Color45
const Color46 = compatterminal.Color46
const Color47 = compatterminal.Color47
const Color48 = compatterminal.Color48
const Color49 = compatterminal.Color49
const Color50 = compatterminal.Color50
const Color51 = compatterminal.Color51
const Color52 = compatterminal.Color52
const Color53 = compatterminal.Color53
const Color54 = compatterminal.Color54
const Color55 = compatterminal.Color55
const Color56 = compatterminal.Color56
const Color57 = compatterminal.Color57
const Color58 = compatterminal.Color58
const Color59 = compatterminal.Color59
const Color60 = compatterminal.Color60
const Color61 = compatterminal.Color61
const Color62 = compatterminal.Color62
const Color63 = compatterminal.Color63
const Color64 = compatterminal.Color64
const Color65 = compatterminal.Color65
const Color66 = compatterminal.Color66
const Color67 = compatterminal.Color67
const Color68 = compatterminal.Color68
const Color69 = compatterminal.Color69
const Color70 = compatterminal.Color70
const Color71 = compatterminal.Color71
const Color72 = compatterminal.Color72
const Color73 = compatterminal.Color73
const Color74 = compatterminal.Color74
const Color75 = compatterminal.Color75
const Color76 = compatterminal.Color76
const Color77 = compatterminal.Color77
const Color78 = compatterminal.Color78
const Color79 = compatterminal.Color79
const Color80 = compatterminal.Color80
const Color81 = compatterminal.Color81
const Color82 = compatterminal.Color82
const Color83 = compatterminal.Color83
const Color84 = compatterminal.Color84
const Color85 = compatterminal.Color85
const Color86 = compatterminal.Color86
const Color87 = compatterminal.Color87
const Color88 = compatterminal.Color88
const Color89 = compatterminal.Color89
const Color90 = compatterminal.Color90
const Color91 = compatterminal.Color91
const Color92 = compatterminal.Color92
const Color93 = compatterminal.Color93
const Color94 = compatterminal.Color94
const Color95 = compatterminal.Color95
const Color96 = compatterminal.Color96
const Color97 = compatterminal.Color97
const Color98 = compatterminal.Color98
const Color99 = compatterminal.Color99
const ColorAliceBlue = compatterminal.ColorAliceBlue
const ColorAntiqueWhite = compatterminal.ColorAntiqueWhite
const ColorAqua = compatterminal.ColorAqua
const ColorAquaMarine = compatterminal.ColorAquaMarine
const ColorAzure = compatterminal.ColorAzure
const ColorBeige = compatterminal.ColorBeige
const ColorBisque = compatterminal.ColorBisque
const ColorBlack = compatterminal.ColorBlack
const ColorBlanchedAlmond = compatterminal.ColorBlanchedAlmond
const ColorBlue = compatterminal.ColorBlue
const ColorBlueViolet = compatterminal.ColorBlueViolet
const ColorBrown = compatterminal.ColorBrown
const ColorBurlyWood = compatterminal.ColorBurlyWood
const ColorCadetBlue = compatterminal.ColorCadetBlue
const ColorChartreuse = compatterminal.ColorChartreuse
const ColorChocolate = compatterminal.ColorChocolate
const ColorCoral = compatterminal.ColorCoral
const ColorCornflowerBlue = compatterminal.ColorCornflowerBlue
const ColorCornsilk = compatterminal.ColorCornsilk
const ColorCrimson = compatterminal.ColorCrimson
const ColorDarkBlue = compatterminal.ColorDarkBlue
const ColorDarkCyan = compatterminal.ColorDarkCyan
const ColorDarkGoldenrod = compatterminal.ColorDarkGoldenrod
const ColorDarkGray = compatterminal.ColorDarkGray
const ColorDarkGreen = compatterminal.ColorDarkGreen
const ColorDarkGrey = compatterminal.ColorDarkGrey
const ColorDarkKhaki = compatterminal.ColorDarkKhaki
const ColorDarkMagenta = compatterminal.ColorDarkMagenta
const ColorDarkOliveGreen = compatterminal.ColorDarkOliveGreen
const ColorDarkOrange = compatterminal.ColorDarkOrange
const ColorDarkOrchid = compatterminal.ColorDarkOrchid
const ColorDarkRed = compatterminal.ColorDarkRed
const ColorDarkSalmon = compatterminal.ColorDarkSalmon
const ColorDarkSeaGreen = compatterminal.ColorDarkSeaGreen
const ColorDarkSlateBlue = compatterminal.ColorDarkSlateBlue
const ColorDarkSlateGray = compatterminal.ColorDarkSlateGray
const ColorDarkSlateGrey = compatterminal.ColorDarkSlateGrey
const ColorDarkTurquoise = compatterminal.ColorDarkTurquoise
const ColorDarkViolet = compatterminal.ColorDarkViolet
const ColorDeepPink = compatterminal.ColorDeepPink
const ColorDeepSkyBlue = compatterminal.ColorDeepSkyBlue
const ColorDefault = compatterminal.ColorDefault
const ColorDimGray = compatterminal.ColorDimGray
const ColorDimGrey = compatterminal.ColorDimGrey
const ColorDodgerBlue = compatterminal.ColorDodgerBlue
const ColorFireBrick = compatterminal.ColorFireBrick
const ColorFloralWhite = compatterminal.ColorFloralWhite
const ColorForestGreen = compatterminal.ColorForestGreen
const ColorFuchsia = compatterminal.ColorFuchsia
const ColorGainsboro = compatterminal.ColorGainsboro
const ColorGhostWhite = compatterminal.ColorGhostWhite
const ColorGold = compatterminal.ColorGold
const ColorGoldenrod = compatterminal.ColorGoldenrod
const ColorGray = compatterminal.ColorGray
const ColorGreen = compatterminal.ColorGreen
const ColorGreenYellow = compatterminal.ColorGreenYellow
const ColorGrey = compatterminal.ColorGrey
const ColorHoneydew = compatterminal.ColorHoneydew
const ColorHotPink = compatterminal.ColorHotPink
const ColorIndianRed = compatterminal.ColorIndianRed
const ColorIndigo = compatterminal.ColorIndigo
const ColorIsRGB = compatterminal.ColorIsRGB
const ColorIvory = compatterminal.ColorIvory
const ColorKhaki = compatterminal.ColorKhaki
const ColorLavender = compatterminal.ColorLavender
const ColorLavenderBlush = compatterminal.ColorLavenderBlush
const ColorLawnGreen = compatterminal.ColorLawnGreen
const ColorLemonChiffon = compatterminal.ColorLemonChiffon
const ColorLightBlue = compatterminal.ColorLightBlue
const ColorLightCoral = compatterminal.ColorLightCoral
const ColorLightCyan = compatterminal.ColorLightCyan
const ColorLightGoldenrodYellow = compatterminal.ColorLightGoldenrodYellow
const ColorLightGray = compatterminal.ColorLightGray
const ColorLightGreen = compatterminal.ColorLightGreen
const ColorLightGrey = compatterminal.ColorLightGrey
const ColorLightPink = compatterminal.ColorLightPink
const ColorLightSalmon = compatterminal.ColorLightSalmon
const ColorLightSeaGreen = compatterminal.ColorLightSeaGreen
const ColorLightSkyBlue = compatterminal.ColorLightSkyBlue
const ColorLightSlateGray = compatterminal.ColorLightSlateGray
const ColorLightSlateGrey = compatterminal.ColorLightSlateGrey
const ColorLightSteelBlue = compatterminal.ColorLightSteelBlue
const ColorLightYellow = compatterminal.ColorLightYellow
const ColorLime = compatterminal.ColorLime
const ColorLimeGreen = compatterminal.ColorLimeGreen
const ColorLinen = compatterminal.ColorLinen
const ColorMaroon = compatterminal.ColorMaroon
const ColorMediumAquamarine = compatterminal.ColorMediumAquamarine
const ColorMediumBlue = compatterminal.ColorMediumBlue
const ColorMediumOrchid = compatterminal.ColorMediumOrchid
const ColorMediumPurple = compatterminal.ColorMediumPurple
const ColorMediumSeaGreen = compatterminal.ColorMediumSeaGreen
const ColorMediumSlateBlue = compatterminal.ColorMediumSlateBlue
const ColorMediumSpringGreen = compatterminal.ColorMediumSpringGreen
const ColorMediumTurquoise = compatterminal.ColorMediumTurquoise
const ColorMediumVioletRed = compatterminal.ColorMediumVioletRed
const ColorMidnightBlue = compatterminal.ColorMidnightBlue
const ColorMintCream = compatterminal.ColorMintCream
const ColorMistyRose = compatterminal.ColorMistyRose
const ColorMoccasin = compatterminal.ColorMoccasin
const ColorNavajoWhite = compatterminal.ColorNavajoWhite
const ColorNavy = compatterminal.ColorNavy
const ColorNone = compatterminal.ColorNone
const ColorOldLace = compatterminal.ColorOldLace
const ColorOlive = compatterminal.ColorOlive
const ColorOliveDrab = compatterminal.ColorOliveDrab
const ColorOrange = compatterminal.ColorOrange
const ColorOrangeRed = compatterminal.ColorOrangeRed
const ColorOrchid = compatterminal.ColorOrchid
const ColorPaleGoldenrod = compatterminal.ColorPaleGoldenrod
const ColorPaleGreen = compatterminal.ColorPaleGreen
const ColorPaleTurquoise = compatterminal.ColorPaleTurquoise
const ColorPaleVioletRed = compatterminal.ColorPaleVioletRed
const ColorPapayaWhip = compatterminal.ColorPapayaWhip
const ColorPeachPuff = compatterminal.ColorPeachPuff
const ColorPeru = compatterminal.ColorPeru
const ColorPink = compatterminal.ColorPink
const ColorPlum = compatterminal.ColorPlum
const ColorPowderBlue = compatterminal.ColorPowderBlue
const ColorPurple = compatterminal.ColorPurple
const ColorRebeccaPurple = compatterminal.ColorRebeccaPurple
const ColorRed = compatterminal.ColorRed
const ColorReset = compatterminal.ColorReset
const ColorRosyBrown = compatterminal.ColorRosyBrown
const ColorRoyalBlue = compatterminal.ColorRoyalBlue
const ColorSaddleBrown = compatterminal.ColorSaddleBrown
const ColorSalmon = compatterminal.ColorSalmon
const ColorSandyBrown = compatterminal.ColorSandyBrown
const ColorSeaGreen = compatterminal.ColorSeaGreen
const ColorSeashell = compatterminal.ColorSeashell
const ColorSienna = compatterminal.ColorSienna
const ColorSilver = compatterminal.ColorSilver
const ColorSkyblue = compatterminal.ColorSkyblue
const ColorSlateBlue = compatterminal.ColorSlateBlue
const ColorSlateGray = compatterminal.ColorSlateGray
const ColorSlateGrey = compatterminal.ColorSlateGrey
const ColorSnow = compatterminal.ColorSnow
const ColorSpecial = compatterminal.ColorSpecial
const ColorSpringGreen = compatterminal.ColorSpringGreen
const ColorSteelBlue = compatterminal.ColorSteelBlue
const ColorTan = compatterminal.ColorTan
const ColorTeal = compatterminal.ColorTeal
const ColorThistle = compatterminal.ColorThistle
const ColorTomato = compatterminal.ColorTomato
const ColorTurquoise = compatterminal.ColorTurquoise
const ColorValid = compatterminal.ColorValid
const ColorViolet = compatterminal.ColorViolet
const ColorWheat = compatterminal.ColorWheat
const ColorWhite = compatterminal.ColorWhite
const ColorWhiteSmoke = compatterminal.ColorWhiteSmoke
const ColorYellow = compatterminal.ColorYellow
const ColorYellowGreen = compatterminal.ColorYellowGreen
const CursorStyleBlinkingBar = compatterminal.CursorStyleBlinkingBar
const CursorStyleBlinkingBlock = compatterminal.CursorStyleBlinkingBlock
const CursorStyleBlinkingUnderline = compatterminal.CursorStyleBlinkingUnderline
const CursorStyleDefault = compatterminal.CursorStyleDefault
const CursorStyleSteadyBar = compatterminal.CursorStyleSteadyBar
const CursorStyleSteadyBlock = compatterminal.CursorStyleSteadyBlock
const CursorStyleSteadyUnderline = compatterminal.CursorStyleSteadyUnderline
const DitheringFloydSteinberg = compatui.DitheringFloydSteinberg
const DitheringNone = compatui.DitheringNone
const EncodingFallbackASCII = compatterminal.EncodingFallbackASCII
const EncodingFallbackFail = compatterminal.EncodingFallbackFail
const EncodingFallbackUTF8 = compatterminal.EncodingFallbackUTF8
const FlexColumn = compatui.FlexColumn
const FlexColumnCSS = compatui.FlexColumnCSS
const FlexRow = compatui.FlexRow
const FlexRowCSS = compatui.FlexRowCSS
const KeyACK = compatterminal.KeyACK
const KeyBEL = compatterminal.KeyBEL
const KeyBS = compatterminal.KeyBS
const KeyBackspace = compatterminal.KeyBackspace
const KeyBackspace2 = compatterminal.KeyBackspace2
const KeyBacktab = compatterminal.KeyBacktab
const KeyCAN = compatterminal.KeyCAN
const KeyCR = compatterminal.KeyCR
const KeyCancel = compatterminal.KeyCancel
const KeyCapsLock = compatterminal.KeyCapsLock
const KeyCenter = compatterminal.KeyCenter
const KeyClear = compatterminal.KeyClear
const KeyCtrlA = compatterminal.KeyCtrlA
const KeyCtrlB = compatterminal.KeyCtrlB
const KeyCtrlBackslash = compatterminal.KeyCtrlBackslash
const KeyCtrlC = compatterminal.KeyCtrlC
const KeyCtrlCarat = compatterminal.KeyCtrlCarat
const KeyCtrlD = compatterminal.KeyCtrlD
const KeyCtrlE = compatterminal.KeyCtrlE
const KeyCtrlF = compatterminal.KeyCtrlF
const KeyCtrlG = compatterminal.KeyCtrlG
const KeyCtrlH = compatterminal.KeyCtrlH
const KeyCtrlI = compatterminal.KeyCtrlI
const KeyCtrlJ = compatterminal.KeyCtrlJ
const KeyCtrlK = compatterminal.KeyCtrlK
const KeyCtrlL = compatterminal.KeyCtrlL
const KeyCtrlLeftSq = compatterminal.KeyCtrlLeftSq
const KeyCtrlM = compatterminal.KeyCtrlM
const KeyCtrlN = compatterminal.KeyCtrlN
const KeyCtrlO = compatterminal.KeyCtrlO
const KeyCtrlP = compatterminal.KeyCtrlP
const KeyCtrlQ = compatterminal.KeyCtrlQ
const KeyCtrlR = compatterminal.KeyCtrlR
const KeyCtrlRightSq = compatterminal.KeyCtrlRightSq
const KeyCtrlS = compatterminal.KeyCtrlS
const KeyCtrlSpace = compatterminal.KeyCtrlSpace
const KeyCtrlT = compatterminal.KeyCtrlT
const KeyCtrlU = compatterminal.KeyCtrlU
const KeyCtrlUnderscore = compatterminal.KeyCtrlUnderscore
const KeyCtrlV = compatterminal.KeyCtrlV
const KeyCtrlW = compatterminal.KeyCtrlW
const KeyCtrlX = compatterminal.KeyCtrlX
const KeyCtrlY = compatterminal.KeyCtrlY
const KeyCtrlZ = compatterminal.KeyCtrlZ
const KeyDC1 = compatterminal.KeyDC1
const KeyDC2 = compatterminal.KeyDC2
const KeyDC3 = compatterminal.KeyDC3
const KeyDC4 = compatterminal.KeyDC4
const KeyDEL = compatterminal.KeyDEL
const KeyDLE = compatterminal.KeyDLE
const KeyDelete = compatterminal.KeyDelete
const KeyDown = compatterminal.KeyDown
const KeyDownLeft = compatterminal.KeyDownLeft
const KeyDownRight = compatterminal.KeyDownRight
const KeyEM = compatterminal.KeyEM
const KeyENQ = compatterminal.KeyENQ
const KeyEOT = compatterminal.KeyEOT
const KeyESC = compatterminal.KeyESC
const KeyETB = compatterminal.KeyETB
const KeyETX = compatterminal.KeyETX
const KeyEnd = compatterminal.KeyEnd
const KeyEnter = compatterminal.KeyEnter
const KeyEsc = compatterminal.KeyEsc
const KeyEscape = compatterminal.KeyEscape
const KeyExit = compatterminal.KeyExit
const KeyF1 = compatterminal.KeyF1
const KeyF10 = compatterminal.KeyF10
const KeyF11 = compatterminal.KeyF11
const KeyF12 = compatterminal.KeyF12
const KeyF13 = compatterminal.KeyF13
const KeyF14 = compatterminal.KeyF14
const KeyF15 = compatterminal.KeyF15
const KeyF16 = compatterminal.KeyF16
const KeyF17 = compatterminal.KeyF17
const KeyF18 = compatterminal.KeyF18
const KeyF19 = compatterminal.KeyF19
const KeyF2 = compatterminal.KeyF2
const KeyF20 = compatterminal.KeyF20
const KeyF21 = compatterminal.KeyF21
const KeyF22 = compatterminal.KeyF22
const KeyF23 = compatterminal.KeyF23
const KeyF24 = compatterminal.KeyF24
const KeyF25 = compatterminal.KeyF25
const KeyF26 = compatterminal.KeyF26
const KeyF27 = compatterminal.KeyF27
const KeyF28 = compatterminal.KeyF28
const KeyF29 = compatterminal.KeyF29
const KeyF3 = compatterminal.KeyF3
const KeyF30 = compatterminal.KeyF30
const KeyF31 = compatterminal.KeyF31
const KeyF32 = compatterminal.KeyF32
const KeyF33 = compatterminal.KeyF33
const KeyF34 = compatterminal.KeyF34
const KeyF35 = compatterminal.KeyF35
const KeyF36 = compatterminal.KeyF36
const KeyF37 = compatterminal.KeyF37
const KeyF38 = compatterminal.KeyF38
const KeyF39 = compatterminal.KeyF39
const KeyF4 = compatterminal.KeyF4
const KeyF40 = compatterminal.KeyF40
const KeyF41 = compatterminal.KeyF41
const KeyF42 = compatterminal.KeyF42
const KeyF43 = compatterminal.KeyF43
const KeyF44 = compatterminal.KeyF44
const KeyF45 = compatterminal.KeyF45
const KeyF46 = compatterminal.KeyF46
const KeyF47 = compatterminal.KeyF47
const KeyF48 = compatterminal.KeyF48
const KeyF49 = compatterminal.KeyF49
const KeyF5 = compatterminal.KeyF5
const KeyF50 = compatterminal.KeyF50
const KeyF51 = compatterminal.KeyF51
const KeyF52 = compatterminal.KeyF52
const KeyF53 = compatterminal.KeyF53
const KeyF54 = compatterminal.KeyF54
const KeyF55 = compatterminal.KeyF55
const KeyF56 = compatterminal.KeyF56
const KeyF57 = compatterminal.KeyF57
const KeyF58 = compatterminal.KeyF58
const KeyF59 = compatterminal.KeyF59
const KeyF6 = compatterminal.KeyF6
const KeyF60 = compatterminal.KeyF60
const KeyF61 = compatterminal.KeyF61
const KeyF62 = compatterminal.KeyF62
const KeyF63 = compatterminal.KeyF63
const KeyF64 = compatterminal.KeyF64
const KeyF7 = compatterminal.KeyF7
const KeyF8 = compatterminal.KeyF8
const KeyF9 = compatterminal.KeyF9
const KeyFF = compatterminal.KeyFF
const KeyFS = compatterminal.KeyFS
const KeyGS = compatterminal.KeyGS
const KeyHelp = compatterminal.KeyHelp
const KeyHome = compatterminal.KeyHome
const KeyInsert = compatterminal.KeyInsert
const KeyLF = compatterminal.KeyLF
const KeyLeft = compatterminal.KeyLeft
const KeyMenu = compatterminal.KeyMenu
const KeyNAK = compatterminal.KeyNAK
const KeyNUL = compatterminal.KeyNUL
const KeyNumLock = compatterminal.KeyNumLock
const KeyPause = compatterminal.KeyPause
const KeyPgDn = compatterminal.KeyPgDn
const KeyPgUp = compatterminal.KeyPgUp
const KeyPrint = compatterminal.KeyPrint
const KeyRS = compatterminal.KeyRS
const KeyRight = compatterminal.KeyRight
const KeyRune = compatterminal.KeyRune
const KeySI = compatterminal.KeySI
const KeySO = compatterminal.KeySO
const KeySOH = compatterminal.KeySOH
const KeySTX = compatterminal.KeySTX
const KeySUB = compatterminal.KeySUB
const KeySYN = compatterminal.KeySYN
const KeyScrollLock = compatterminal.KeyScrollLock
const KeyTAB = compatterminal.KeyTAB
const KeyTab = compatterminal.KeyTab
const KeyUS = compatterminal.KeyUS
const KeyUp = compatterminal.KeyUp
const KeyUpLeft = compatterminal.KeyUpLeft
const KeyUpRight = compatterminal.KeyUpRight
const KeyVT = compatterminal.KeyVT
const ModAlt = compatterminal.ModAlt
const ModCtrl = compatterminal.ModCtrl
const ModHyper = compatterminal.ModHyper
const ModMeta = compatterminal.ModMeta
const ModNone = compatterminal.ModNone
const ModShift = compatterminal.ModShift
const MouseButtonEvents = compatterminal.MouseButtonEvents
const MouseConsumed = compatui.MouseConsumed
const MouseDragEvents = compatterminal.MouseDragEvents
const MouseLeftClick = compatui.MouseLeftClick
const MouseLeftDoubleClick = compatui.MouseLeftDoubleClick
const MouseLeftDown = compatui.MouseLeftDown
const MouseLeftUp = compatui.MouseLeftUp
const MouseMiddleClick = compatui.MouseMiddleClick
const MouseMiddleDoubleClick = compatui.MouseMiddleDoubleClick
const MouseMiddleDown = compatui.MouseMiddleDown
const MouseMiddleUp = compatui.MouseMiddleUp
const MouseMotionEvents = compatterminal.MouseMotionEvents
const MouseMove = compatui.MouseMove
const MouseRightClick = compatui.MouseRightClick
const MouseRightDoubleClick = compatui.MouseRightDoubleClick
const MouseRightDown = compatui.MouseRightDown
const MouseRightUp = compatui.MouseRightUp
const MouseScrollDown = compatui.MouseScrollDown
const MouseScrollLeft = compatui.MouseScrollLeft
const MouseScrollRight = compatui.MouseScrollRight
const MouseScrollUp = compatui.MouseScrollUp
const RuneBTee = compatterminal.RuneBTee
const RuneBlock = compatterminal.RuneBlock
const RuneBoard = compatterminal.RuneBoard
const RuneBullet = compatterminal.RuneBullet
const RuneCkBoard = compatterminal.RuneCkBoard
const RuneDArrow = compatterminal.RuneDArrow
const RuneDegree = compatterminal.RuneDegree
const RuneDiamond = compatterminal.RuneDiamond
const RuneGEqual = compatterminal.RuneGEqual
const RuneHLine = compatterminal.RuneHLine
const RuneLArrow = compatterminal.RuneLArrow
const RuneLEqual = compatterminal.RuneLEqual
const RuneLLCorner = compatterminal.RuneLLCorner
const RuneLRCorner = compatterminal.RuneLRCorner
const RuneLTee = compatterminal.RuneLTee
const RuneLantern = compatterminal.RuneLantern
const RuneNEqual = compatterminal.RuneNEqual
const RunePi = compatterminal.RunePi
const RunePlMinus = compatterminal.RunePlMinus
const RunePlus = compatterminal.RunePlus
const RuneRArrow = compatterminal.RuneRArrow
const RuneRTee = compatterminal.RuneRTee
const RuneS1 = compatterminal.RuneS1
const RuneS3 = compatterminal.RuneS3
const RuneS7 = compatterminal.RuneS7
const RuneS9 = compatterminal.RuneS9
const RuneSterling = compatterminal.RuneSterling
const RuneTTee = compatterminal.RuneTTee
const RuneUArrow = compatterminal.RuneUArrow
const RuneULCorner = compatterminal.RuneULCorner
const RuneURCorner = compatterminal.RuneURCorner
const RuneVLine = compatterminal.RuneVLine
const SemigraphicsHorizontalEllipsis = compatui.SemigraphicsHorizontalEllipsis
const TrueColor = compatui.TrueColor
const UnderlineStyleCurly = compatterminal.UnderlineStyleCurly
const UnderlineStyleDashed = compatterminal.UnderlineStyleDashed
const UnderlineStyleDotted = compatterminal.UnderlineStyleDotted
const UnderlineStyleDouble = compatterminal.UnderlineStyleDouble
const UnderlineStyleNone = compatterminal.UnderlineStyleNone
const UnderlineStyleSolid = compatterminal.UnderlineStyleSolid
const WheelDown = compatterminal.WheelDown
const WheelLeft = compatterminal.WheelLeft
const WheelRight = compatterminal.WheelRight
const WheelUp = compatterminal.WheelUp

VARIABLES

var Borders = compatui.Borders
    Borders is a startup value (maps share entries). Use configuration setters
    for backend globals.

var ColorNames = compatterminal.ColorNames
    ColorNames is a startup value (maps share entries). Use configuration
    setters for backend globals.

var ColorValues = compatterminal.ColorValues
    ColorValues is a startup value (maps share entries). Use configuration
    setters for backend globals.

var ErrEventQFull = compatterminal.ErrEventQFull
    ErrEventQFull is a startup value (maps share entries). Use configuration
    setters for backend globals.

var ErrNoCharset = compatterminal.ErrNoCharset
    ErrNoCharset is a startup value (maps share entries). Use configuration
    setters for backend globals.

var ErrNoScreen = compatterminal.ErrNoScreen
    ErrNoScreen is a startup value (maps share entries). Use configuration
    setters for backend globals.

var ErrTermNotFound = compatterminal.ErrTermNotFound
    ErrTermNotFound is a startup value (maps share entries). Use configuration
    setters for backend globals.

var InputFieldFloat = compatui.InputFieldFloat
    InputFieldFloat is a startup value (maps share entries). Use configuration
    setters for backend globals.

var InputFieldInteger = compatui.InputFieldInteger
    InputFieldInteger is a startup value (maps share entries). Use configuration
    setters for backend globals.

var InputFieldMaxLength = compatui.InputFieldMaxLength
    InputFieldMaxLength is a startup value (maps share entries). Use
    configuration setters for backend globals.

var KeyNames = compatterminal.KeyNames
    KeyNames is a startup value (maps share entries). Use configuration setters
    for backend globals.

var RuneFallbacks = compatterminal.RuneFallbacks
    RuneFallbacks is a startup value (maps share entries). Use configuration
    setters for backend globals.

var SemigraphicJoints = compatui.SemigraphicJoints
    SemigraphicJoints is a startup value (maps share entries). Use configuration
    setters for backend globals.

var StyleDefault = compatterminal.StyleDefault
    StyleDefault is a startup value (maps share entries). Use configuration
    setters for backend globals.

var WidgetStyles = compatui.Styles
    WidgetStyles is a startup value (maps share entries). Use configuration
    setters for backend globals.


FUNCTIONS

func ANSIWriter(writer io.Writer) io.Writer
    ANSIWriter forwards to the SDK compatibility API.

func BorderColor(theme, profile string, styles Styles, focused bool, background tcell.Color) tcell.Color
    BorderColor selects a border color for the actual background and focus
    state.

func CandidateTokensJSON() string
    CandidateTokensJSON returns the shared draft candidate data.

func CellText(text string, width int) string
    CellText clips literal text at grapheme boundaries. A trailing ~ marks loss.

func ControlStyle(palette Palette, state ControlState, focused bool) (tcell.Style, error)
    ControlStyle resolves shared roles without replacing the host's data or
    focus. Markers are low-level state metadata; built-in views omit disabled
    prefixes.

func ControlStyleOnSurface(palette Palette, state ControlState, focused bool, surface string) (tcell.Style, error)
    ControlStyleOnSurface binds ordinary control text to a host-selected
    surface. Selection and edited backgrounds remain explicit; ControlStyle
    stays raw.

func DimRegion(screen tcell.Screen, rect CellRect)
    DimRegion draws a shadow over a clipped rectangle while preserving complete
    glyphs and clearing wide glyphs crossing either horizontal boundary. Outside
    styles are preserved; the caller draws the card afterwards and owns redraws.

func Escape(text string) string
    Escape forwards to the SDK compatibility API.

func GetDefaultFormFieldHeight() int
    GetDefaultFormFieldHeight forwards to the SDK compatibility API.

func GetDefaultFormFieldWidth() int
    GetDefaultFormFieldWidth forwards to the SDK compatibility API.

func GetDoubleClickInterval() time.Duration
    GetDoubleClickInterval forwards to the SDK compatibility API.

func GetNewLine() string
    GetNewLine forwards to the SDK compatibility API.

func GetTabSize() int
    GetTabSize forwards to the SDK compatibility API.

func GraphemeIndex(text string, byteOffset int) (int, error)
    GraphemeIndex converts an exact UTF-8 byte boundary to a grapheme index.
    Offsets inside a combining sequence or wide/emoji cluster are rejected.

func GridKey(e *tcell.EventKey) string
func MenuKey(e *tcell.EventKey) (string, string)
    MenuKey maps component-local keys only. Hosts assign F10, Alt and global
    keys.

func NavigationKey(e *tcell.EventKey) string
func Print(screen Screen, text string, x, y, maxWidth, align int, color Color) (int, int)
    Print forwards to the SDK compatibility API.

func PrintJoinedSemigraphics(screen Screen, x, y int, ch rune, style Style)
    PrintJoinedSemigraphics forwards to the SDK compatibility API.

func PrintSimple(screen Screen, text string, x, y int)
    PrintSimple forwards to the SDK compatibility API.

func ProfileForColors(count int, limited bool) string
    ProfileForColors translates host-reported color capability without terminal
    I/O.

func RegisterEncoding(charset string, enc Encoding)
    RegisterEncoding forwards to the SDK compatibility API.

func SetBorders(value BorderSymbols)
    SetBorders forwards to the SDK compatibility API.

func SetDefaultFormFieldHeight(value int)
    SetDefaultFormFieldHeight forwards to the SDK compatibility API.

func SetDefaultFormFieldWidth(value int)
    SetDefaultFormFieldWidth forwards to the SDK compatibility API.

func SetDoubleClickInterval(value time.Duration)
    SetDoubleClickInterval forwards to the SDK compatibility API.

func SetEncodingFallback(fb EncodingFallback)
    SetEncodingFallback forwards to the SDK compatibility API.

func SetNewLine(value string)
    SetNewLine forwards to the SDK compatibility API.

func SetSemigraphicJoints(value map[string]rune)
    SetSemigraphicJoints forwards to the SDK compatibility API.

func SetTabSize(value int)
    SetTabSize forwards to the SDK compatibility API.

func SetWidgetStyles(value WidgetTheme)
    SetWidgetStyles forwards to the SDK compatibility API.

func SplitGlyph(rows, ascii, grip bool, side, collapsed SplitSide) rune
    SplitGlyph returns the divider or the action arrow at its grip.

func SyntaxPaletteRole(role string) string
    SyntaxPaletteRole maps semantic syntax styles to existing shared role
    colors. Rendering binds these foregrounds to the actual surface, never a
    token box.

func SyntaxRoleStyle(role string) string
    SyntaxRoleStyle returns the shared palette fallback for a semantic token.
    Unknown roles and identifiers use body. This never changes the source text.

func SyntaxStyleFunc(styles Styles) func(string, Style) Style
    SyntaxStyleFunc adapts the existing seven-role Go syntax colors, including
    monochrome and limited-color attributes, to a shared editor's optional hook.

func TaggedStringWidth(text string) (width int)
    TaggedStringWidth forwards to the SDK compatibility API.

func TextKey(e *tcell.EventKey) (string, string)
func TextOnSurface(palette Palette, role, surface string) (tcell.Style, error)
    TextOnSurface binds a text role to the actual surface without changing
    tokens. Use a better surface foreground below the role target (disabled 2:1,
    others 4.5:1). Use raw palette styles for explicit field, selection, edit or
    custom backgrounds.

func TranslateANSI(text string) string
    TranslateANSI forwards to the SDK compatibility API.

func Unescape(text string) string
    Unescape forwards to the SDK compatibility API.

func WideSafeScreen(screen tcell.Screen) tcell.Screen
    WideSafeScreen returns a tcell Screen that repairs overlapping wide glyphs
    before each positioned write. Pass it to the entire popup/card Draw call.
    SetContent, SetCell, Put, PutStr and PutStrStyled use the same repair. Init,
    Show, Sync, input and terminal ownership are forwarded to the host screen.
    An intersected glyph is replaced by spaces, including its cell just outside
    the drawn area, retaining its old style there. Redraw the background on
    close. An immediate Get/GetContent followed by writing the same cell text
    updates the whole grapheme's style, including when the cell is a wide
    continuation. SetCell with no characters explicitly erases even after a
    read. Draw on the host UI goroutine; cell repairs are not a concurrent
    transaction.

func WordWrap(text string, width int) (lines []string)
    WordWrap forwards to the SDK compatibility API.


TYPES
```

## Application

```go
type Application = compatui.Application
    Application preserves the compatibility type and its methods.

func NewApplication() *Application
    NewApplication forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Application = native.Application

func NewApplication() *Application
    NewApplication forwards to the pinned backend without changing behavior.
```

## AttrMask

```go
type AttrMask = compatterminal.AttrMask
    AttrMask preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type AttrMask = native.AttrMask
```

## Badge

```go
type Badge struct {
	ID, Label string
	Count     *uint64
	Limit     uint64
	State     ControlState
}

func (b Badge) Line(width int) ComponentLine
```

## BorderSymbols

```go
type BorderSymbols = compatui.BorderSymbols
    BorderSymbols preserves the compatibility type and its methods.

func GetBorders() BorderSymbols
    GetBorders forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type BorderSymbols = struct {
	Horizontal       rune
	Vertical         rune
	TopLeft          rune
	TopRight         rune
	BottomLeft       rune
	BottomRight      rune
	LeftT            rune
	RightT           rune
	TopT             rune
	BottomT          rune
	Cross            rune
	HorizontalFocus  rune
	VerticalFocus    rune
	TopLeftFocus     rune
	TopRightFocus    rune
	BottomLeftFocus  rune
	BottomRightFocus rune
}

func GetBorders() BorderSymbols
```

## Box

```go
type Box = compatui.Box
    Box preserves the compatibility type and its methods.

func NewBox() *Box
    NewBox forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Box = native.Box

func NewBox() *Box
    NewBox forwards to the pinned backend without changing behavior.
```

## BreadcrumbView

```go
type BreadcrumbView struct {
	*tview.Box
	Items []PathItem

	OnNavigate func(string)
	// Has unexported fields.
}

func NewBreadcrumbView(items []PathItem, palette Palette) (*BreadcrumbView, error)

func (v *BreadcrumbView) Draw(screen tcell.Screen)

func (v *BreadcrumbView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *BreadcrumbView) SetPalette(palette Palette) error
```

## ButtonMask

```go
type ButtonMask = compatterminal.ButtonMask
    ButtonMask preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type ButtonMask = native.ButtonMask
```

## ByteSyntaxSpan

```go
type ByteSyntaxSpan struct {
	Start, End int
	Role       string
}
    ByteSyntaxSpan is a host lexer range in original UTF-8 bytes, [Start,End).
```

## CellBuffer

```go
type CellBuffer = compatterminal.CellBuffer
    CellBuffer preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type CellBuffer = native.CellBuffer
```

## CellRect

```go
type CellRect struct{ X, Y, Width, Height int }

func MenuPlacement(anchor, viewport CellRect, width, height int) CellRect
    MenuPlacement clamps only the popup rectangle. Hosts choose anchors, panel
    padding and when/where the popup is shown; no backdrop or screen layout is
    owned.

func PopupButtonRects(width int, buttonWidths []int) []CellRect
    PopupButtonRects wraps button widths with a one-cell gap and centers
    each row. Rectangles are local to the content area and use contiguous row
    indices. Use the same rectangles when drawing and routing mouse events.

func (r CellRect) Inset(padding int) CellRect
```

## CellState

```go
type CellState = style.CellState
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type CellState struct {
	Row                               int
	CurrentRow, Null, Edited, InRange bool
}
    CellState describes display state without any database value or app object.
```

## Checkbox

```go
type Checkbox = compatui.Checkbox
    Checkbox preserves the compatibility type and its methods.

func NewCheckbox() *Checkbox
    NewCheckbox forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Checkbox = native.Checkbox

func NewCheckbox() *Checkbox
    NewCheckbox forwards to the pinned backend without changing behavior.
```

## Chip

```go
type Chip struct {
	ID, Label string
	State     ControlState
	Removable bool
}

func (c Chip) Line(width int) ComponentLine

func (c Chip) RequestRemove() ComponentEvent
```

## Choice

```go
type Choice = widgets.Choice
    Aliases keep state and method signatures usable without subpackage imports.

func NewChoice(label string, options []string, selected int, changed func(string, int)) *Choice
    NewChoice creates a drop-down preserving its style inside a Form. Apply
    Styler.Choice or Styler.Form before drawing it.

// Public alias: underlying declaration and methods.
package widgets // import "github.com/leechis7/tuivory/go/internal/widgets"

type Choice struct {
	*tview.DropDown
	// Has unexported fields.
}
    Choice preserves its own colors when a Form reapplies shared input
    attributes. Its open list uses the shared repair for both edges of
    overlapping wide glyphs.

func NewChoice(label string, options []string, selected int, changed func(string, int)) *Choice

func (c *Choice) Draw(screen tcell.Screen)

func (c *Choice) SetFormAttributes(width int, label, background, _, _ tcell.Color) tview.FormItem
```

## Color

```go
type Color = compatterminal.Color
    Color preserves the compatibility type and its methods.

func FindColor(c Color, palette []Color) Color
    FindColor forwards to the SDK compatibility API.

func FromImageColor(imageColor ic.Color) Color
    FromImageColor forwards to the SDK compatibility API.

func GetColor(name string) Color
    GetColor forwards to the SDK compatibility API.

func NewHexColor(v int32) Color
    NewHexColor forwards to the SDK compatibility API.

func NewRGBColor(r, g, b int32) Color
    NewRGBColor forwards to the SDK compatibility API.

func PaletteColor(index int) Color
    PaletteColor forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Color = native.Color

func FindColor(c Color, palette []Color) Color
    FindColor forwards to the pinned backend without changing behavior.

func FromImageColor(imageColor ic.Color) Color
    FromImageColor forwards to the pinned backend without changing behavior.

func GetColor(name string) Color
    GetColor forwards to the pinned backend without changing behavior.

func NewHexColor(v int32) Color
    NewHexColor forwards to the pinned backend without changing behavior.

func NewRGBColor(r, g, b int32) Color
    NewRGBColor forwards to the pinned backend without changing behavior.

func PaletteColor(index int) Color
    PaletteColor forwards to the pinned backend without changing behavior.
```

## Colors

```go
type Colors = style.Colors
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type Colors struct {
	Background, Surface, Footer, Field, Text, Muted, Accent, Button tcell.Color
	Editor, EditorText, FieldText                                   tcell.Color
	// SelectionText is a historical palette snapshot; SDK rendering reads Styles.SelectionFG.
	//
	// Deprecated: Use Styles.SelectionFG to configure or read the selected foreground.
	SelectionText        tcell.Color
	Placeholder, Warning tcell.Color
}
```

## ComponentEvent

```go
type ComponentEvent struct{ Kind, ID string }
```

## ComponentLine

```go
type ComponentLine struct {
	ID, Text, Role, Value string
	Focused               bool
	Spans                 []ComponentSpan
}
```

## ComponentSpan

```go
type ComponentSpan struct {
	Start, Width int
	Text, Role   string
	Focused      bool
}
    ComponentLine is literal presentation data; ID identifies a hit-tested item.
```

## ContainerChild

```go
type ContainerChild struct {
	Item  LayoutItem
	Child tview.Primitive
}
```

## ContainerOptions

```go
type ContainerOptions struct {
	Kind          string // row, column, grid, layers
	Gap, Padding  int
	Rows, Columns []Track
	VirtualWidth  int `json:"virtual_width"`
	VirtualHeight int `json:"virtual_height"`
}
```

## ContainerState

```go
type ContainerState struct {
	Focused, Captured string

	// Has unexported fields.
}
    ContainerState is a backend-neutral focus/hit/drag router. Modal layers
    block lower layers even when the pointer is outside the card. IDs survive
    reflow.

func (s *ContainerState) Eligible(items []LayoutItem) []string

func (s *ContainerState) Hit(items []LayoutItem, rects []NamedRect, x, y int) string

func (s *ContainerState) Move(items []LayoutItem, previous bool) string

func (s *ContainerState) Reconcile(items []LayoutItem)
```

## ContainerView

```go
type ContainerView struct {
	*tview.Box
	Options ContainerOptions
	State   ContainerState
	// CycleFocus enables Tab/Backtab within this container; disable it when a
	// child form owns Tab. Hosts can also call FocusID/MoveFocus explicitly.
	CycleFocus bool

	ScrollX, ScrollY int
	// Has unexported fields.
}

func NewColumn(children []ContainerChild, palette Palette) (*ContainerView, error)

func NewContainer(options ContainerOptions, children []ContainerChild, palette Palette) (*ContainerView, error)

func NewLayerStack(children []ContainerChild, palette Palette) (*ContainerView, error)

func NewLayoutGrid(rows, columns []Track, children []ContainerChild, palette Palette) (*ContainerView, error)

func NewRow(children []ContainerChild, palette Palette) (*ContainerView, error)

func (v *ContainerView) AtTabBoundary(previous bool) bool

func (v *ContainerView) Blur()

func (v *ContainerView) CancelPointer()
    CancelPointer lets a parent layer cancel a nested gesture.

func (v *ContainerView) Draw(screen tcell.Screen)

func (v *ContainerView) Focus(delegate func(tview.Primitive))

func (v *ContainerView) FocusID(id string) bool

func (v *ContainerView) InputHandler() func(*tcell.EventKey, func(tview.Primitive))

func (v *ContainerView) InvalidateLayerInput()
    InvalidateLayerInput cancels gestures before the app switches a workspace
    without replacing a child. Call on the UI event loop.

func (v *ContainerView) Layout() ([]NamedRect, error)

func (v *ContainerView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *ContainerView) MoveFocus(previous bool) string

func (v *ContainerView) PasteHandler() func(string, func(tview.Primitive))

func (v *ContainerView) SetChildren(children []ContainerChild) error

func (v *ContainerView) SetFrontInput(enabled bool, passThrough func(x, y int) bool)
    SetFrontInput confines input to the last visible layer. passThrough may
    allow pointer input behind it at explicit screen coordinates. Keep this
    container mounted as the input root while changing its children.

func (v *ContainerView) SetOptions(options ContainerOptions) error

func (v *ContainerView) SetPalette(p Palette) error

func (v *ContainerView) StyleChildren() []tview.Primitive
```

## Control

```go
type Control struct {
	*Form
	ID string
}
    Control is a standalone input, check, select or button backed by the same
    form model. Data, eligibility and activation remain host-owned.

func NewButton(id, label string) (*Control, error)

func NewCheck(id, label string, checked bool) (*Control, error)

func NewControl(field FormField) (*Control, error)

func NewInput(id, label, value string, secret bool) (*Control, error)

func NewSelect(id, label string, options []FormOption, choice string) (*Control, error)

func (c *Control) Layout(w, h int) []ComponentLine
```

## ControlState

```go
type ControlState struct {
	Disabled bool `json:"disabled"`
	ReadOnly bool `json:"read_only"`
	Busy     bool `json:"busy"`
	Selected bool `json:"selected"`
	Edited   bool `json:"edited"`
	Invalid  bool `json:"invalid"`
}
    ControlState describes independent host-owned states. Read-only and busy
    controls remain focusable so their contents and status can be inspected.

func (s ControlState) Visual() ControlVisual
    Visual preserves every state marker even when a higher-priority color wins.
```

## ControlVisual

```go
type ControlVisual struct {
	Role, Markers                    string
	Focusable, Activatable, Editable bool
}
```

## CursorStyle

```go
type CursorStyle = compatterminal.CursorStyle
    CursorStyle preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type CursorStyle = native.CursorStyle
```

## DataState

```go
type DataState struct{ Kind, Text, Detail string }
    DataState is a reusable loading/empty/error/ready view without fetching
    data.

func (s DataState) Layout(width int) []ComponentLine
```

## Density

```go
type Density string

const (
	DensityAuto        Density = "auto"
	DensityCompact     Density = "compact"
	DensityComfortable Density = "comfortable"
)
```

## DragMove

```go
type DragMove string

const (
	DragPrevious DragMove = "previous"
	DragNext     DragMove = "next"
	DragInside   DragMove = "inside"
	DragOutside  DragMove = "outside"
)
```

## DragOptions

```go
type DragOptions struct {
	Threshold               int
	AutoScroll, HoverExpand bool
	Locked                  []string
}
    DragOptions controls local interaction. Zero Threshold means two cells.
    Locked blocks source and target IDs (including host-disabled tree nodes).
    AutoScroll advances one item per edge move; HoverExpand is opt-in/immediate.
```

## DragPointer

```go
type DragPointer struct {
	Action              string
	X, Y, Width, Height int
}
```

## DragState

```go
type DragState struct {
	Phase, Result      string
	SourceID, TargetID string
	Position           DropPosition
	Allowed            bool
	Reason             string

	// Has unexported fields.
}
    DragState owns only transient preview state. Cancel leaves application
    data, selection, focus, expansion and scroll untouched. Result is
    drop/reject/cancel/stale.

func (d *DragState) Cancel()

func (d *DragState) Captured() bool

func (d *DragState) RenderKey(key string)
    RenderKey cancels a captured gesture if the host moves/resizes/restyles
    the component. Call every frame; Go views and Rust widgets do this
    automatically.
```

## DrawerPlacement

```go
type DrawerPlacement struct {
	Rect    CellRect
	Overlay bool
}

func DrawerLayout(parent CellRect, preferred, minContent int) DrawerPlacement
```

## DropDown

```go
type DropDown = compatui.DropDown
    DropDown preserves the compatibility type and its methods.

func NewDropDown() *DropDown
    NewDropDown forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type DropDown = native.DropDown

func NewDropDown() *DropDown
    NewDropDown forwards to the pinned backend without changing behavior.
```

## DropPosition

```go
type DropPosition string
    DropPosition is relative to a stable target ID; inside appends a last child.

const (
	DropBefore DropPosition = "before"
	DropAfter  DropPosition = "after"
	DropInside DropPosition = "inside"
)
```

## DropRequest

```go
type DropRequest struct {
	SourceID, TargetID string
	Position           DropPosition
	Revision           uint64
}
    DropRequest never changes source data. Hosts approve it before ApplyDrop.
    Revision rejects requests against replaced data, even if IDs still exist.
```

## Encoding

```go
type Encoding = compatterminal.Encoding
    Encoding preserves the compatibility type and its methods.

func GetEncoding(charset string) Encoding
    GetEncoding forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Encoding = encoding.Encoding
```

## EncodingFallback

```go
type EncodingFallback = compatterminal.EncodingFallback
    EncodingFallback preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EncodingFallback = native.EncodingFallback
```

## Event

```go
type Event = compatterminal.Event
    Event preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Event = native.Event
```

## EventClipboard

```go
type EventClipboard = compatterminal.EventClipboard
    EventClipboard preserves the compatibility type and its methods.

func NewEventClipboard(data []byte) *EventClipboard
    NewEventClipboard forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventClipboard = native.EventClipboard

func NewEventClipboard(data []byte) *EventClipboard
    NewEventClipboard forwards to the pinned backend without changing behavior.
```

## EventError

```go
type EventError = compatterminal.EventError
    EventError preserves the compatibility type and its methods.

func NewEventError(err error) *EventError
    NewEventError forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventError = native.EventError

func NewEventError(err error) *EventError
    NewEventError forwards to the pinned backend without changing behavior.
```

## EventFocus

```go
type EventFocus = compatterminal.EventFocus
    EventFocus preserves the compatibility type and its methods.

func NewEventFocus(focused bool) *EventFocus
    NewEventFocus forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventFocus = native.EventFocus

func NewEventFocus(focused bool) *EventFocus
    NewEventFocus forwards to the pinned backend without changing behavior.
```

## EventHandler

```go
type EventHandler = compatterminal.EventHandler
    EventHandler preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventHandler = native.EventHandler
```

## EventInterrupt

```go
type EventInterrupt = compatterminal.EventInterrupt
    EventInterrupt preserves the compatibility type and its methods.

func NewEventInterrupt(data interface{}) *EventInterrupt
    NewEventInterrupt forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventInterrupt = native.EventInterrupt

func NewEventInterrupt(data interface{}) *EventInterrupt
    NewEventInterrupt forwards to the pinned backend without changing behavior.
```

## EventKey

```go
type EventKey = compatterminal.EventKey
    EventKey preserves the compatibility type and its methods.

func NewEventKey(k Key, ch rune, mod ModMask) *EventKey
    NewEventKey forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventKey = native.EventKey

func NewEventKey(k Key, ch rune, mod ModMask) *EventKey
    NewEventKey forwards to the pinned backend without changing behavior.
```

## EventMouse

```go
type EventMouse = compatterminal.EventMouse
    EventMouse preserves the compatibility type and its methods.

func NewEventMouse(x, y int, btn ButtonMask, mod ModMask) *EventMouse
    NewEventMouse forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventMouse = native.EventMouse

func NewEventMouse(x, y int, btn ButtonMask, mod ModMask) *EventMouse
    NewEventMouse forwards to the pinned backend without changing behavior.
```

## EventPaste

```go
type EventPaste = compatterminal.EventPaste
    EventPaste preserves the compatibility type and its methods.

func NewEventPaste(start bool) *EventPaste
    NewEventPaste forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventPaste = native.EventPaste

func NewEventPaste(start bool) *EventPaste
    NewEventPaste forwards to the pinned backend without changing behavior.
```

## EventResize

```go
type EventResize = compatterminal.EventResize
    EventResize preserves the compatibility type and its methods.

func NewEventResize(width, height int) *EventResize
    NewEventResize forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventResize = native.EventResize

func NewEventResize(width, height int) *EventResize
    NewEventResize forwards to the pinned backend without changing behavior.
```

## EventTime

```go
type EventTime = compatterminal.EventTime
    EventTime preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type EventTime = native.EventTime
```

## Flex

```go
type Flex = compatui.Flex
    Flex preserves the compatibility type and its methods.

func NewFlex() *Flex
    NewFlex forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Flex = native.Flex

func NewFlex() *Flex
    NewFlex forwards to the pinned backend without changing behavior.
```

## FocusStack

```go
type FocusStack struct {
	// Has unexported fields.
}
    FocusStack is host-owned state for a root scope and modal popup scopes.
    It owns neither framework widgets nor a terminal/event loop. The zero value
    must be initialized with NewFocusStack before use.

func NewFocusStack(rootID string, targets []FocusTarget) (*FocusStack, error)

func (s *FocusStack) Close(id string) error
    Close requires the exact top ID, rejecting stale callbacks. The host may
    explicitly close a non-dismissible popup when its work is complete.

func (s *FocusStack) Depth() int

func (s *FocusStack) Focus(id string) bool
    Focus affects only the active scope, including for mouse input.

func (s *FocusStack) Focused() string

func (s *FocusStack) Move(backwards bool) string

func (s *FocusStack) Open(id string, targets []FocusTarget, initial string, dismissible bool) error
    Open captures the parent focus. Empty scopes still block background input.

func (s *FocusStack) RequestClose() *PopupCloseRequest
    RequestClose handles Escape without changing the stack. The host must
    approve and call Close; outside pointer input is only blocked, never
    auto-dismissed.

func (s *FocusStack) Route(targetScope string) InputRoute
    Route uses an empty target for keyboard input. A click must supply its hit
    scope ID; input aimed at an inactive/unknown scope is consumed by the host.

func (s *FocusStack) ScopeID() string

func (s *FocusStack) Targets() []FocusTarget

func (s *FocusStack) Update(scopeID string, targets []FocusTarget) error
    Update reconciles IDs after host data changes. Invalid updates are atomic.
```

## FocusTarget

```go
type FocusTarget struct {
	ID     string       `json:"id"`
	State  ControlState `json:"state"`
	Hidden bool         `json:"hidden"`
}
```

## Form

```go
type Form struct {
	// Has unexported fields.
}

func NewForm(fields []FormField) (*Form, error)

func (f *Form) AtTabBoundary(previous bool) bool

func (f *Form) Click(id, option string) FormEvent
    Click commits an enabled option, or activates a button/check/select.
    Text clicks focus only.

func (f *Form) Fields() []FormField

func (f *Form) Focus(id string) bool

func (f *Form) Focused() string

func (f *Form) Handle(action, text string) FormEvent

func (f *Form) Layout(width, height int) []ComponentLine
    Layout follows the focused field vertically. The visible caret is
    presentation only; it is never inserted into Value or copied data.

func (f *Form) Missing() []string

func (f *Form) SelectText(id string, anchor, cursor int) bool

func (f *Form) SetFeedback(id, help, message string) bool

func (f *Form) SetState(id string, state ControlState) bool

func (f *Form) Value(id string) (string, bool)
    Value is the explicit raw-value access path, including secret inputs.
```

## FormEvent

```go
type FormEvent struct {
	Kind, ID string
	Text     string // Non-secret clipboard request; the host performs clipboard I/O.
	Missing  []string
}

func FormKey(form *Form, e *tcell.EventKey) FormEvent
```

## FormField

```go
type FormField struct {
	ID, Kind, Label, Help, Error, Value, Choice, Action string
	Options                                             []FormOption
	State                                               ControlState
	Required, Checked, Open                             bool
	Pending                                             string
	Cursor                                              int // Grapheme index, never a byte offset.
}
```

## FormItem

```go
type FormItem = compatui.FormItem
    FormItem preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type FormItem = native.FormItem
```

## FormOption

```go
type FormOption struct {
	ID, Label string
	Disabled  bool
}
```

## Frame

```go
type Frame = compatui.Frame
    Frame preserves the compatibility type and its methods.

func NewFrame(primitive Primitive) *Frame
    NewFrame forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Frame = native.Frame

func NewFrame(primitive Primitive) *Frame
    NewFrame forwards to the pinned backend without changing behavior.
```

## Grid

```go
type Grid struct {
	RowID, ColumnID, SelectedRow, SelectedColumn, SortColumn, SortDirection string
	Row, Column, Top, Left                                                  int
	WholeRow                                                                bool
	Empty                                                                   string

	Labels map[string]string
	Status GridDataStatus

	// Has unexported fields.
}

func NewGrid(columns []GridColumn, source GridSource) (*Grid, error)

func (g *Grid) ApplySource(revision uint64, source GridSource) bool

func (g *Grid) AutoFitColumn(id string, height int) bool

func (g *Grid) BeginEdit(first string) bool

func (g *Grid) CancelEdit()

func (g *Grid) CancelPaste()

func (g *Grid) Click(rowID, kind string, x, width, height int) GridEvent
    Click is the legacy row-ID and horizontal-coordinate mouse entry point.

    Deprecated: Use Pointer for local mouse coordinates, or Focus and Handle for
    programmatic selection/sorting.

func (g *Grid) CloseDetails()

func (g *Grid) ColumnLayout() []GridColumnLayout

func (g *Grid) ColumnOptions(id string) GridColumnOptions

func (g *Grid) Columns() []GridColumn

func (g *Grid) EditCursor(width, height int) (GridCursor, bool)
    EditCursor returns a visible editor position for this viewport. Pending,
    NULL, invalidated, uneditable and clipped editors have no caret. Focus is
    view-owned.

func (g *Grid) EditInput(action, text string) GridEvent
    EditInput consumes only internal editor actions. Submit/next/previous wait
    for ResolveEdit.

func (g *Grid) EditSession() (GridEditSession, bool)

func (g *Grid) FindNext(previous bool) (GridCellRef, bool)
    FindNext is bounded and scans only the supplied (loaded) source, wrapping
    once.

func (g *Grid) Focus(rowID, columnID string) bool

func (g *Grid) Geometry(width, height int) GridGeometry

func (g *Grid) Handle(action string, height int) GridEvent

func (g *Grid) HideColumn(id string, hidden bool) bool

func (g *Grid) Input(e InputEvent, width, height int) GridEvent
    Input routes only grid-local keys/paste. Hosts keep global bindings and
    clipboard I/O.

func (g *Grid) InvalidateRequests()
    InvalidateRequests rejects late edits/pastes and data responses on host
    context changes.

func (g *Grid) Layout(width, height int) []ComponentLine

func (g *Grid) MoveColumn(id string, at int) bool

func (g *Grid) MoveEditable(previous bool) bool

func (g *Grid) OpenDetails() bool

func (g *Grid) Options() GridOptions

func (g *Grid) PendingPaste() (GridPasteRequest, bool)

func (g *Grid) PinColumn(id, side string) bool

func (g *Grid) Pointer(action string, x, y, width, height int, extend bool) GridEvent
    Pointer consumes local grid coordinates. Hosts translate their own mouse
    protocol; down/move/up support range dragging and header-divider resizing.

func (g *Grid) RequestFilter(query string) GridEvent

func (g *Grid) RequestPage() GridEvent

func (g *Grid) RequestPaste(text string, o GridPasteOptions) (GridPasteRequest, error)
    RequestPaste parses quoted TSV, validates the whole batch and never mutates
    source values.

func (g *Grid) RequestSearch(query string) GridEvent

func (g *Grid) ResizeColumn(id string, width int) bool

func (g *Grid) ResolveEdit(id uint64, message string, source GridSource) bool
    ResolveEdit accepts only the active pending request. A source is applied
    only on success.

func (g *Grid) ResolvePaste(id uint64, source GridSource) bool

func (g *Grid) RestoreViewState(s GridViewState) error
    RestoreViewState requires the same column schema. Missing row IDs fall back
    safely.

func (g *Grid) Revision() uint64

func (g *Grid) SaveViewState() GridViewState

func (g *Grid) SelectRange(r GridRange) bool

func (g *Grid) SelectedRange() GridRange

func (g *Grid) SelectionMode() string

func (g *Grid) SetCellInfo(info func(GridRecord, GridColumn) GridCellInfo)

func (g *Grid) SetColumnLayout(layout []GridColumnLayout) error
    SetColumnLayout validates atomically; at least one column must remain
    visible.

func (g *Grid) SetColumnOptions(id string, o GridColumnOptions) error

func (g *Grid) SetDetailsEnabled(enabled bool)
    SetDetailsEnabled opts into built-in handling of the existing details
    request.

func (g *Grid) SetEditOptions(o GridEditOptions)

func (g *Grid) SetFind(query string, o GridFindOptions)

func (g *Grid) SetOptions(o GridOptions) error

func (g *Grid) SetRowDraft(lookup func(string) GridRowDraft, dimDeletes bool)
    SetRowDraft looks up the draft by stable row ID. Pass nil to clear the
    lookup. The grid does not apply the draft or change which cells are
    editable.

func (g *Grid) SetRowEdited(fn func(GridRecord) bool)
    SetRowEdited supplies an independent aggregate gutter marker without
    coloring cells.

func (g *Grid) SetSelectionMode(mode string) error

func (g *Grid) SetSource(source GridSource)

func (g *Grid) StatusItems() []StatusItem
    StatusItems may be rendered separately by the public StatusView as well.
```

## GridCellInfo

```go
type GridCellInfo struct {
	Display                   string
	HasDisplay, Null, Numeric bool
	State                     ControlState
	Metadata                  string
}
    GridCellInfo is host presentation metadata. GridRecord.Cells remain raw
    values.
```

## GridCellRef

```go
type GridCellRef struct{ RowID, ColumnID string }
```

## GridChange

```go
type GridChange struct {
	RowID, ColumnID string
	Value           GridValue
}
```

## GridColors

```go
type GridColors = style.GridColors
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type GridColors struct{ Background, Stripe, Header, Current, RangeBG, Divider, Muted tcell.Color }
```

## GridColumn

```go
type GridColumn struct {
	ID, Label string
	Width     int
	Editable  bool
}
```

## GridColumnLayout

```go
type GridColumnLayout struct {
	ID, Pin string
	Hidden  bool
}
    GridColumnLayout orders every column by stable ID. Pin is "", "left",
    or "right".
```

## GridColumnOptions

```go
type GridColumnOptions struct {
	Align              string // left, center, right, numeric (host-classified numeric cells).
	MinWidth, MaxWidth int
	AutoFit            bool // Measure only the displayed window; never scan the source.
	Expand             int
	Overflow           string // ellipsis (default), clip, scroll.
}
```

## GridCursor

```go
type GridCursor struct {
	X, Y  int
	Width int
}
    GridCursor is an editor caret in local terminal-cell coordinates, not bytes.
    Views apply their own origin, focus and final screen clipping.
```

## GridDataStatus

```go
type GridDataStatus struct {
	TotalRows               int // 0: use loaded source length.
	Metadata, Filter, Error string
	Loading, HasMore        bool
}
```

## GridEditOptions

```go
type GridEditOptions struct {
	Enabled, StartTyping, AllowNull bool
	// Prepare may reject a cell or supply its typed initial value. It must not mutate the grid.
	Prepare func(GridRecord, GridColumn) (GridValue, bool)
}
```

## GridEditSession

```go
type GridEditSession struct {
	ID              uint64
	RowID, ColumnID string
	Original, Value GridValue
	Pending         bool
	Error           string
}
```

## GridEvent

```go
type GridEvent struct{ Kind, RowID, ColumnID, Text, Direction string }
```

## GridFindOptions

```go
type GridFindOptions struct {
	CaseSensitive, UseDisplay bool
	MaxCells                  int
}
```

## GridGeometry

```go
type GridGeometry struct {
	Top, Left, Gutter, HeaderRows, FooterRows, BodyRows, Stride int
	Columns                                                     []GridSpan
}
```

## GridOptions

```go
type GridOptions struct {
	RowNumbers, HideMarkers, VerticalLines, HorizontalLines, Striped, UseSurface                 bool
	HideHeader, ScrollHeader, StatusBar, ASCII                                                   bool
	HighlightCell, HighlightRow, PreserveEdited, HideSelectionMarker, ShowCellMarkers            bool
	DisableKeyboard, DisableMouse, DisableEditing, DisableCopy, DisableResize, DisableHeaderSort bool
	Padding, RowSpacing, GutterWidth, MaxCopyCells                                               int
	Selection                                                                                    string   // Empty preserves the current mode; cell, row, or range.
	StatusFields                                                                                 []string // nil: all built-in status items.
}
    GridOptions configures the existing Grid; its zero value preserves v0.2.0.
    SetOptions never replaces data, IDs, column widths, or stored selections.

func GridPreset(name string) (GridOptions, error)

func (o GridOptions) WithDensity(name string) (GridOptions, error)
    WithDensity returns a spacing option bundle; other options are retained.
```

## GridPasteOptions

```go
type GridPasteOptions struct {
	MaxCells  int
	NullText  string
	ParseNull bool
}
```

## GridPasteRequest

```go
type GridPasteRequest struct {
	ID      uint64
	Changes []GridChange
}
```

## GridRange

```go
type GridRange struct{ AnchorRow, AnchorColumn, EndRow, EndColumn string }
```

## GridRecord

```go
type GridRecord struct {
	ID    string
	Cells map[string]string
	State ControlState
}
```

## GridRowDraft

```go
type GridRowDraft uint8
    GridRowDraft is an application-owned, uncommitted row change.

const (
	GridRowNormal GridRowDraft = iota
	GridRowAdded
	GridRowModified
	GridRowDeleted
)
```

## GridSource

```go
type GridSource interface {
	Len() int
	Row(int) GridRecord
	IndexOf(string) int
}
    GridSource enables lazy/windowed application data. IndexOf must locate
    stable IDs without a full scan for large sources; Row returns data only on
    demand.
```

## GridSpan

```go
type GridSpan struct {
	ID           string
	Start, Width int
}
```

## GridValue

```go
type GridValue struct {
	Text string
	Null bool
}
```

## GridViewState

```go
type GridViewState struct {
	Columns                                                            []GridColumnLayout
	Widths                                                             map[string]int
	ColumnOptions                                                      map[string]GridColumnOptions
	RowID, ColumnID, TopRowID, LeftColumnID, SortColumn, SortDirection string
	Selected                                                           GridRange
	SelectedRow, SelectedColumn, Selection, Filter                     string
}
    GridViewState is plain host-persisted state; no file I/O is performed.
```

## Help

```go
type Help struct {
	// Has unexported fields.
}

func NewHelp(items []Shortcut) (*Help, error)

func (h *Help) Layout(width, height int) []ComponentLine
```

## Image

```go
type Image = compatui.Image
    Image preserves the compatibility type and its methods.

func NewImage() *Image
    NewImage forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Image = native.Image

func NewImage() *Image
    NewImage forwards to the pinned backend without changing behavior.
```

## InputEvent

```go
type InputEvent struct {
	Kind      string   `json:"kind"`
	Key       string   `json:"key,omitempty"`
	Text      string   `json:"text,omitempty"`
	Modifiers []string `json:"modifiers,omitempty"`
	Phase     string   `json:"phase,omitempty"`
	X         int      `json:"x,omitempty"`
	Y         int      `json:"y,omitempty"`
	Button    string   `json:"button,omitempty"`
	Width     int      `json:"width,omitempty"`
	Height    int      `json:"height,omitempty"`
}
    InputEvent is the language-neutral terminal input envelope. Positions are
    screen cells; text is original UTF-8. Modifiers use shift,ctrl,alt,meta
    order. Applications handle global keys before forwarding EditingAction to a
    model.

func InputFromKey(e *terminal.EventKey) InputEvent

func InputFromMouse(action ui.MouseAction, e *terminal.EventMouse) InputEvent

func PasteInput(text string) InputEvent

func ResizeInput(width, height int) InputEvent

func (e InputEvent) EditingAction() (string, string)
    EditingAction returns a model action/request, never clipboard or business
    I/O. Enter inserts a newline; a form host can map enter to activate/submit
    instead.
```

## InputField

```go
type InputField = compatui.InputField
    InputField preserves the compatibility type and its methods.

func NewInputField() *InputField
    NewInputField forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type InputField = native.InputField

func NewInputField() *InputField
    NewInputField forwards to the pinned backend without changing behavior.
```

## InputProcessor

```go
type InputProcessor = compatterminal.InputProcessor
    InputProcessor preserves the compatibility type and its methods.

func NewInputProcessor(eq chan<- Event) InputProcessor
    NewInputProcessor forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type InputProcessor = native.InputProcessor

func NewInputProcessor(eq chan<- Event) InputProcessor
    NewInputProcessor forwards to the pinned backend without changing behavior.
```

## InputRoute

```go
type InputRoute struct {
	ScopeID string
	Blocked bool
}
```

## Key

```go
type Key = compatterminal.Key
    Key preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Key = native.Key
```

## LayerInput

```go
type LayerInput struct {
	// Has unexported fields.
}
    LayerInput enforces a front layer and retains ownership of pointer gestures.
    A host supplies stable layer IDs, hit tests, and an explicit pass-through
    decision for each pointer position. Its zero value has no front restriction.

func (s *LayerInput) Invalidate() []string
    Invalidate cancels recorded presses and blocks their remaining move,
    up and click events. It does not change the current front layer.

func (s *LayerInput) KeyboardTarget(focused string) string
    KeyboardTarget applies equally to keyboard and paste. No focus means that
    input is consumed. A pointer pass-through never grants keyboard access.

func (s *LayerInput) Pointer(action string, button int, hit string, through bool) LayerRoute
    Pointer routes down, move, up, click, double or wheel actions. Use a
    consistent button ID throughout each gesture (zero for buttonless move and
    wheel). Pass-through only affects hit testing; drag and release stay with
    the press.

func (s *LayerInput) SetFront(id string) []string
    SetFront changes the input scope. Cancel gestures on each returned layer ID.
    Invalidate explicitly when replacing the contents of a layer with the same
    ID.
```

## LayerRoute

```go
type LayerRoute struct {
	Target, Action string
}
    LayerRoute identifies a recipient of pointer input. An empty Target consumes
    the action. Action can be "click" when a backend double click crossed
    scopes.
```

## LayoutItem

```go
type LayoutItem struct {
	ID                      string
	Track                   Track
	Row, Column             int
	RowSpan                 int `json:"row_span"`
	ColumnSpan              int `json:"column_span"`
	Hidden, Modal, Centered bool
	Disabled                bool
	Drawer                  string // "left" or "right" for an edge-attached layer.
	// Layer size: zero expands to available space. Nonzero X/Y are inset offsets.
	Area CellRect
}
```

## LineRun

```go
type LineRun struct {
	Text, Role, ID string
	Start, Width   int
}
    LineRun is a literal cell range. Empty IDs are decorations, never actions.

func Breadcrumbs(items []PathItem, width int) []LineRun
```

## ListEvent

```go
type ListEvent struct{ Kind, ID, Query string }
```

## ListItem

```go
type ListItem struct {
	ID, Label, Secondary, Shortcut, Icon, ASCIIIcon string
	Disabled, Separator                             bool
}
```

## ListModel

```go
type ListModel struct {
	Focused, Selected, Query string
	Empty                    string
	// Has unexported fields.
}

func NewList(items []ListItem) (*ListModel, error)

func (m *ListModel) Focus(id string) bool

func (m *ListModel) Handle(action string, height int) ListEvent

func (m *ListModel) Items() []ListItem

func (m *ListModel) Layout(width, height int, ascii bool) []ComponentLine

func (m *ListModel) SetItems(items []ListItem) error

func (m *ListModel) SetQuery(query string) ListEvent
```

## MemoryRows

```go
type MemoryRows struct {
	// Has unexported fields.
}

func NewMemoryRows(rows []GridRecord) (*MemoryRows, error)

func (m *MemoryRows) IndexOf(id string) int

func (m *MemoryRows) Len() int

func (m *MemoryRows) Row(n int) GridRecord
```

## Menu

```go
type Menu struct {
	BackLabel, EmptyLabel string
	// Has unexported fields.
}

func NewMenu(items []MenuItem) (*Menu, error)

func (m *Menu) Back() MenuEvent

func (m *Menu) BarClick(x, width int) MenuEvent

func (m *Menu) BarFocusedID() string

func (m *Menu) BarLayout(width int) MenuBarLayout
    BarLayout compacts padding before moving whole items behind the right-edge
    overflow control.

func (m *Menu) Click(id string) MenuEvent

func (m *Menu) Close() MenuEvent

func (m *Menu) ContentSize() (int, int)
    ContentSize excludes the host panel's border/padding.

func (m *Menu) Focus(id string) bool

func (m *Menu) FocusedID() string

func (m *Menu) Handle(action, value string, height int) MenuEvent

func (m *Menu) HandleBar(action, value string) MenuEvent

func (m *Menu) Items() []MenuItem

func (m *Menu) Layout(width, height int, ascii bool) []ComponentLine

func (m *Menu) Open(id, returnID string) MenuEvent

func (m *Menu) Opened() bool

func (m *Menu) OverflowOpened() bool
    OverflowOpened reports whether the bar’s overflow menu or one of its
    submenus is open.

func (m *Menu) Path() []string

func (m *Menu) PopupAnchor(bar, source CellRect) CellRect
    PopupAnchor uses the open menu bar item's visible cell range. A context menu
    and its submenus remain anchored to source, as does a menu with no visible
    bar item.

func (m *Menu) ReturnID() string

func (m *Menu) SetItems(items []MenuItem) (MenuEvent, error)
    SetItems validates atomically and preserves surviving IDs.
    A removed/disabled open ancestor closes the popup explicitly so the host can
    restore its caller.

func (m *Menu) Title() string
```

## MenuBarCell

```go
type MenuBarCell struct {
	ID, Text, Role string
	Start, Width   int
	Focused        bool
}
```

## MenuBarLayout

```go
type MenuBarLayout struct {
	Cells          []MenuBarCell
	Previous, Next bool
}
```

## MenuBorder

```go
type MenuBorder uint8
    MenuBorder chooses the frame drawn by a PanelView around a MenuView.

const (
	MenuBorderSingle MenuBorder = iota
	MenuBorderDouble
)
```

## MenuEvent

```go
type MenuEvent struct{ Kind, ID, ReturnID string }
```

## MenuItem

```go
type MenuItem struct {
	ID, Parent, Label, Secondary, Shortcut, Mnemonic, Icon, ASCIIIcon string
	Disabled, Separator                                               bool
}
    MenuItem is host-supplied content and eligibility. Parent IDs describe
    groups; Shortcut is display text, not an application-global key binding.
```

## MenuView

```go
type MenuView struct {
	*RowsView
	ASCII       bool
	PopupBorder MenuBorder
}
    MenuView uses selection cues independently of focus. Its enclosing PanelView
    uses PopupBorder, which NewMenuView defaults to double. Both borders support
    ASCII.

func NewMenuView(model *Menu, palette Palette, ascii bool, onEvent func(MenuEvent)) (*MenuView, error)
```

## ModMask

```go
type ModMask = compatterminal.ModMask
    ModMask preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type ModMask = native.ModMask
```

## Modal

```go
type Modal = compatui.Modal
    Modal preserves the compatibility type and its methods.

func NewModal() *Modal
    NewModal forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package widgets // import "github.com/leechis7/tuivory/go/internal/widgets"

type Modal struct {
	*tview.Modal

	// Has unexported fields.
}
    Modal retains the backend's focus, input, mouse and callback machinery while
    fitting its message and wrapping buttons to the current terminal size.
    The embedded Modal is available for explicit backend interoperability.

func NewModal() *Modal

func (m *Modal) AddButtons(labels []string) *Modal

func (m *Modal) ClearButtons() *Modal

func (m *Modal) Draw(screen tcell.Screen)
    Draw prioritizes reachable buttons over message text at small heights.
    Form scrolling keeps the focused button visible when even wrapped rows
    cannot fit.

func (m *Modal) SetBackgroundColor(color tcell.Color) *Modal

func (m *Modal) SetButtonActivatedStyle(style tcell.Style) *Modal

func (m *Modal) SetButtonBackgroundColor(color tcell.Color) *Modal

func (m *Modal) SetButtonStyle(style tcell.Style) *Modal

func (m *Modal) SetButtonTextColor(color tcell.Color) *Modal

func (m *Modal) SetDoneFunc(done func(int, string)) *Modal

func (m *Modal) SetFocus(index int) *Modal

func (m *Modal) SetText(text string) *Modal

func (m *Modal) SetTextColor(color tcell.Color) *Modal
```

## MouseAction

```go
type MouseAction = compatui.MouseAction
    MouseAction preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type MouseAction = native.MouseAction
```

## MouseFlags

```go
type MouseFlags = compatterminal.MouseFlags
    MouseFlags preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type MouseFlags = native.MouseFlags
```

## NamedRect

```go
type NamedRect struct {
	ID   string
	Rect CellRect
}

func ComputeContainer(bounds CellRect, items []LayoutItem, options ContainerOptions) ([]NamedRect, error)

func StackRects(parent CellRect, items []StackItem, tokens SpacingTokens, vertical bool) ([]NamedRect, []string, error)
```

## Notice

```go
type Notice struct {
	ID, Text, Detail, Severity string
	Priority                   int
	Persistent                 bool
	ExpiresAt                  uint64
	Actions                    []NoticeAction
}
```

## NoticeAction

```go
type NoticeAction struct {
	ID, Label string
	Disabled  bool
}
```

## NoticeEvent

```go
type NoticeEvent struct{ Kind, ID, Action string }
```

## NoticeQueue

```go
type NoticeQueue struct {
	Focused string
	// Has unexported fields.
}

func NewNoticeQueue(capacity int) (*NoticeQueue, error)

func (q *NoticeQueue) Dismiss(id string) bool

func (q *NoticeQueue) Expire(now uint64) []NoticeEvent

func (q *NoticeQueue) Handle(action string, now uint64, height int) NoticeEvent

func (q *NoticeQueue) Layout(width, height int, now uint64) []ComponentLine

func (q *NoticeQueue) Push(n Notice) error

func (q *NoticeQueue) Visible(now uint64) []Notice
```

## Pages

```go
type Pages = compatui.Pages
    Pages preserves the compatibility type and its methods.

func NewPages() *Pages
    NewPages forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Pages = native.Pages

func NewPages() *Pages
    NewPages forwards to the pinned backend without changing behavior.
```

## Pair

```go
type Pair = style.Pair
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type Pair struct {
	FG, BG tcell.Color
	Bold   bool
}

func (p Pair) Style() tcell.Style
```

## Palette

```go
type Palette = style.Palette
    Aliases keep state and method signatures usable without subpackage imports.

func GridPalette(palette Palette) Palette
    GridPalette returns derived semantic styles without changing shared token
    roles. Existing grid.* overrides in palette are retained.

func MenuPalette(base Palette, theme, profile string) (Palette, error)
    MenuPalette returns a copy of base with any missing menu roles supplied by
    the shared theme/profile. A nil base returns just the three menu roles.

func Resolve(source TokenPalette) (Palette, error)
    Resolve converts language-neutral palette values to terminal styles.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type Palette map[string]Pair

func Resolve(source tokens.Palette) (Palette, error)
    Resolve preserves ANSI indices instead of substituting reference RGB values.
```

## PanelView

```go
type PanelView struct {
	*tview.Box
	Child tview.Primitive

	ASCII bool
	// Has unexported fields.
}
    PanelView wraps a host-owned primitive; no content or event callbacks are
    replaced.

func NewPanelView(child tview.Primitive, palette Palette) (*PanelView, error)

func (v *PanelView) AtTabBoundary(previous bool) bool

func (v *PanelView) Blur()

func (v *PanelView) CancelPointer()

func (v *PanelView) Draw(screen tcell.Screen)

func (v *PanelView) Focus(delegate func(tview.Primitive))

func (v *PanelView) GetBorder() bool

func (v *PanelView) HasFocus() bool

func (v *PanelView) InputHandler() func(*tcell.EventKey, func(tview.Primitive))

func (v *PanelView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *PanelView) PasteHandler() func(string, func(tview.Primitive))

func (v *PanelView) SetBorder(show bool) *PanelView

func (v *PanelView) SetPalette(palette Palette) error

func (v *PanelView) SetRect(x, y, w, h int)

func (v *PanelView) StyleChildren() []tview.Primitive
```

## PathItem

```go
type PathItem struct{ ID, Label string }
```

## PopupCloseRequest

```go
type PopupCloseRequest struct{ ID, Reason string }
```

## PopupLayout

```go
type PopupLayout struct{ Bounds, Card, Shadow CellRect }
    PopupLayout describes the full allocation, interactive card, and shifted
    shadow. Card and Shadow fit Bounds. Only a wide glyph crossing an edge may
    be repaired in an adjacent cell, preserving the outside style.

func PopupPlacement(anchor, viewport CellRect, width, height int, shadow ShadowOptions) PopupLayout
    PopupPlacement positions the whole card+shadow footprint near a host anchor.
    width/height request the card size; clipping may shrink it on narrow
    screens. Existing MenuPlacement remains the no-shadow card-only helper.

func (l PopupLayout) ShadowRegions() [2]CellRect
    ShadowRegions returns disjoint right and bottom strips, excluding the card.
    Paint these instead of the full shifted rectangle so layered attributes do
    not leak into the child widget, especially with Dim-mode shadows.
```

## Primitive

```go
type Primitive = compatui.Primitive
    Primitive preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Primitive = native.Primitive
```

## Progress

```go
type Progress struct {
	ID, Label, Status, Message, CancelLabel string
	Current, Total                          uint64
	Cancellable                             bool
}

func (p Progress) Layout(width int, frame uint64) []ComponentLine

func (p Progress) RequestCancel() NoticeEvent
```

## Roles

```go
type Roles = widgets.Roles
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package widgets // import "github.com/leechis7/tuivory/go/internal/widgets"

type Roles struct {
	Surfaces map[*tview.Box]style.Surface
	Text     map[*tview.TextView]style.TextRole
	Tree     map[*tview.TreeNode]style.TextRole
}
    Roles describes host-owned semantic roles. Missing entries use canvas/body.
    Reuse the same bindings when applying a new Styler; there is no global
    registry.
```

## RowsView

```go
type RowsView struct {
	// Cursor optionally supplies a local backend cursor, without changing its shape/blink.
	Cursor func(int, int) (GridCursor, bool)

	*tview.Box
	Rows        func(int, int) []ComponentLine
	Key         func(*tcell.EventKey)
	Paste       func(string)
	TabBoundary func(bool) bool
	Click       func(ComponentLine)
	Pointer     func(ComponentLine, int)

	// PreserveBackgrounds keeps explicit row/span backgrounds for grid or custom composition.
	PreserveBackgrounds bool
	Mouse               func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)
	// SyntaxStyle optionally preserves a host's existing seven-role syntax styles.
	// Selection/disabled spans have already replaced syntax roles before drawing.
	SyntaxStyle func(string, tcell.Style) tcell.Style
	// Has unexported fields.
}
    RowsView renders literal, cell-clipped semantic lines and delegates actions.

func NewBadgeView(badge *Badge, palette Palette) (*RowsView, error)

func NewChipView(chip *Chip, palette Palette, onEvent func(ComponentEvent)) (*RowsView, error)

func NewControlView(control *Control, palette Palette, onEvent func(FormEvent)) (*RowsView, error)

func NewDataStateView(state *DataState, palette Palette) (*RowsView, error)

func NewEditorView(doc *TextDocument, palette Palette, onEvent func(TextEvent)) (*RowsView, error)
    NewEditorView and NewTextViewView share the same literal renderer. Read-only
    is a buffer state, not a second editor implementation. Clipboard events are
    delivered to the host and never executed by the library.

func NewFormView(form *Form, palette Palette, onEvent func(FormEvent)) (*RowsView, error)

func NewGridView(model *Grid, palette Palette, onEvent func(GridEvent)) (*RowsView, error)

func NewHelpView(help *Help, palette Palette) (*RowsView, error)

func NewListView(model *ListModel, palette Palette, ascii bool, onEvent func(ListEvent)) (*RowsView, error)

func NewMenuBarView(model *Menu, palette Palette, onEvent func(MenuEvent)) (*RowsView, error)

func NewNoticeView(queue *NoticeQueue, palette Palette, now func() uint64, onEvent func(NoticeEvent)) (*RowsView, error)

func NewProgressView(progress *Progress, palette Palette, frame func() uint64, onEvent func(NoticeEvent)) (*RowsView, error)

func NewRowsView(rows func(int, int) []ComponentLine, palette Palette) (*RowsView, error)

func NewSearchPickerView(model *SearchPicker, palette Palette, ascii bool, onEvent func(ListEvent)) (*RowsView, error)

func NewTextViewView(doc *TextDocument, palette Palette, onEvent func(TextEvent)) (*RowsView, error)

func (v *RowsView) AtTabBoundary(previous bool) bool

func (v *RowsView) Blur()

func (v *RowsView) CancelPointer()

func (v *RowsView) Draw(screen tcell.Screen)

func (v *RowsView) InputHandler() func(*tcell.EventKey, func(tview.Primitive))

func (v *RowsView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *RowsView) PasteHandler() func(string, func(tview.Primitive))

func (v *RowsView) SetPalette(palette Palette) error
```

## Screen

```go
type Screen = compatterminal.Screen
    Screen preserves the compatibility type and its methods.

func NewConsoleScreen() (Screen, error)
    NewConsoleScreen forwards to the SDK compatibility API.

func NewCursorScreen() (Screen, error)
    NewCursorScreen creates a terminfo screen that preserves terminal cursor
    shape/blink settings. Connect it with Application.SetScreen before Run.
    Like NewScreen, this does not initialize the screen. Requires a usable TTY.

func NewScreen() (Screen, error)
    NewScreen forwards to the SDK compatibility API.

func NewTerminfoScreen() (Screen, error)
    NewTerminfoScreen forwards to the SDK compatibility API.

func NewTerminfoScreenFromTty(tty Tty) (Screen, error)
    NewTerminfoScreenFromTty forwards to the SDK compatibility API.

func NewTerminfoScreenFromTtyTerminfo(tty Tty, ti *Terminfo) (s Screen, e error)
    NewTerminfoScreenFromTtyTerminfo forwards to the SDK compatibility API.

func PasteSafeScreen(screen Screen) Screen
    PasteSafeScreen preserves LF/CRLF pasted through the compatibility
    Application. Its backend collects only Enter keys while pasting;
    raw LF arrives as Ctrl+J. Wrap the screen before Application.SetScreen/Run.
    Outside bracketed paste, Ctrl+J and every other event retain their original
    identity.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Screen = native.Screen

func NewConsoleScreen() (Screen, error)
    NewConsoleScreen forwards to the pinned backend without changing behavior.

func NewScreen() (Screen, error)
    NewScreen forwards to the pinned backend without changing behavior.

func NewTerminfoScreen() (Screen, error)
    NewTerminfoScreen forwards to the pinned backend without changing behavior.

func NewTerminfoScreenFromTty(tty Tty) (Screen, error)
    NewTerminfoScreenFromTty forwards to the pinned backend without changing
    behavior.

func NewTerminfoScreenFromTtyTerminfo(tty Tty, ti *terminfo.Terminfo) (s Screen, e error)
    NewTerminfoScreenFromTtyTerminfo forwards to the pinned backend without
    changing behavior.
```

## SearchPicker

```go
type SearchPicker struct {
	List  *ListModel
	Open  bool
	Value string
}
    SearchPicker composes query entry, a list and pending choice. The host owns
    remote search and popup placement; cancel never changes Value.

func NewSearchPicker(items []ListItem) (*SearchPicker, error)

func (p *SearchPicker) Click(id string) ListEvent

func (p *SearchPicker) Handle(action, text string, height int) ListEvent

func (p *SearchPicker) Layout(width, height int, ascii bool) []ComponentLine
```

## ShadowMode

```go
type ShadowMode string
    ShadowMode selects an optional popup shadow. The zero value is off.

const (
	ShadowOff ShadowMode = "off"
	// ShadowAuto paints a backdrop-aware compact half-row shadow.
	ShadowAuto  ShadowMode = "auto"
	ShadowSolid ShadowMode = "solid"
	ShadowDim   ShadowMode = "dim"
)
```

## ShadowOptions

```go
type ShadowOptions struct {
	Mode    ShadowMode `json:"mode"`
	OffsetX int        `json:"offsetX"`
	OffsetY int        `json:"offsetY"`
	// HideTopCap leaves the original cells above the right shadow intact.
	HideTopCap bool `json:"hideTopCap,omitempty"`
}
    ShadowOptions uses terminal cells. Enabled modes with both offsets zero use
    one cell right and one reserved row down. Auto/solid paint half-block caps:
    OffsetY N paints N-0.5 rows down. Dim remains a whole-cell compatibility
    mode. An explicit zero vertical offset has no half caps. Use Off to remove
    shadows.

func (o ShadowOptions) Layout(bounds CellRect) PopupLayout
    Layout reserves shadow space inside an assigned footprint, retaining at
    least one card cell per nonempty dimension. It performs no drawing or input
    routing.

func (o ShadowOptions) Validate() error
```

## ShadowView

```go
type ShadowView struct {
	*tview.Box
	Child tview.Primitive

	ASCII bool
	// Has unexported fields.
}
    ShadowView wraps any host-owned primitive. Its rectangle includes reserved
    shadow space; Child receives only the card. Shadows never receive input.

func NewShadowView(child tview.Primitive, palette Palette, options ShadowOptions) (*ShadowView, error)

func (v *ShadowView) AtTabBoundary(previous bool) bool

func (v *ShadowView) Blur()

func (v *ShadowView) CancelPointer()

func (v *ShadowView) Draw(screen tcell.Screen)

func (v *ShadowView) Focus(delegate func(tview.Primitive))

func (v *ShadowView) HasFocus() bool

func (v *ShadowView) InRect(x, y int) bool
    InRect deliberately excludes the visual shadow, including for host hit
    tests.

func (v *ShadowView) InputHandler() func(*tcell.EventKey, func(tview.Primitive))

func (v *ShadowView) Layout() PopupLayout
    Layout exposes geometry without moving focus or changing child data.

func (v *ShadowView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *ShadowView) PasteHandler() func(string, func(tview.Primitive))

func (v *ShadowView) SetPalette(palette Palette) error

func (v *ShadowView) SetShadow(options ShadowOptions) error

func (v *ShadowView) StyleChildren() []tview.Primitive
```

## Shortcut

```go
type Shortcut struct {
	Key, Text string
	Priority  int
	Disabled  bool
}
```

## SimCell

```go
type SimCell = compatterminal.SimCell
    SimCell preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type SimCell = native.SimCell
```

## SimulationScreen

```go
type SimulationScreen = compatterminal.SimulationScreen
    SimulationScreen preserves the compatibility type and its methods.

func NewSimulationScreen(charset string) SimulationScreen
    NewSimulationScreen forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type SimulationScreen = native.SimulationScreen

func NewSimulationScreen(charset string) SimulationScreen
    NewSimulationScreen forwards to the pinned backend without changing
    behavior.
```

## SpacingTokens

```go
type SpacingTokens struct{ Gap, Padding, ControlGap, CompactBelow int }

func ResolveSpacing(density Density, columns int) (SpacingTokens, error)
```

## SplitControl

```go
type SplitControl struct {
	// Has unexported fields.
}
    SplitControl adds optional collapse and pointer capture to a SplitSpec.
    Keep a separate control and SplitState for each independently sized axis.

func (c *SplitControl) CancelPointer()

func (c *SplitControl) Captured() bool

func (c *SplitControl) Collapsed() SplitSide

func (c *SplitControl) Dragging() bool

func (c *SplitControl) Layout(spec SplitSpec, state *SplitState, total int) SplitLayout

func (c *SplitControl) Pointer(spec SplitSpec, state *SplitState, total, position int, inside bool, action string, side SplitSide) bool
    Pointer handles down, move, up or cancel on the split axis. inside means the
    pointer is inside the split rectangle, including its perpendicular axis.

func (c *SplitControl) Resize(spec SplitSpec, state *SplitState, total, position int) bool

func (c *SplitControl) Toggle(spec SplitSpec, state *SplitState, total int, side SplitSide) bool
    Toggle is the same action for a keyboard binding, menu or divider click.

func (c *SplitControl) VisibleFocus(activeSecond bool) bool
    VisibleFocus returns the visible panel to which the host should route focus.
```

## SplitLayout

```go
type SplitLayout struct {
	First, Divider, Second int
	Compact                bool
}
```

## SplitSide

```go
type SplitSide uint8
    SplitSide identifies the panel affected by a collapse action.

const (
	SplitNeither SplitSide = iota
	SplitFirst
	SplitSecond
)
```

## SplitSpec

```go
type SplitSpec struct{ FirstMin, SecondMin int }

func (c SplitSpec) Layout(s *SplitState, total int) SplitLayout

func (c SplitSpec) Resize(s *SplitState, total, position int) bool
```

## SplitState

```go
type SplitState struct{ Preferred int }
    SplitState retains the user's preference even when the viewport is compact.
```

## SplitView

```go
type SplitView struct {
	*tview.Box
	First, Second             tview.Primitive
	Spec                      SplitSpec
	State                     *SplitState
	Rows, ActiveSecond, ASCII bool
	CollapseSide              SplitSide
	Control                   *SplitControl

	// Has unexported fields.
}
    SplitView supports columns or rows. Compact mode shows ActiveSecond's pane.
    Hosts route resize keys through ResizeKey when a child owns application
    focus.

func NewSplitView(first, second tview.Primitive, state *SplitState, spec SplitSpec, palette Palette) (*SplitView, error)

func (v *SplitView) Blur()

func (v *SplitView) CancelPointer()

func (v *SplitView) Draw(screen tcell.Screen)

func (v *SplitView) Focus(delegate func(tview.Primitive))

func (v *SplitView) HasFocus() bool

func (v *SplitView) InputHandler() func(*tcell.EventKey, func(tview.Primitive))

func (v *SplitView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *SplitView) PasteHandler() func(string, func(tview.Primitive))

func (v *SplitView) ResizeKey(e *tcell.EventKey) bool

func (v *SplitView) SetPalette(palette Palette) error

func (v *SplitView) StyleChildren() []tview.Primitive

func (v *SplitView) TogglePanel(focus func(tview.Primitive)) bool
    TogglePanel invokes the divider action for an application binding. Pass the
    application's focus callback so a focused hidden child can hand off.
```

## StackItem

```go
type StackItem struct {
	ID                     string
	Min, Preferred, Weight int
}
```

## StackResult

```go
type StackResult struct {
	Slots  []StackSlot
	Hidden []string
	Gap    int
}

func StackLayout(items []StackItem, total, gap int) (StackResult, error)
```

## StackSlot

```go
type StackSlot struct {
	ID          string
	Start, Size int
}
```

## StatusItem

```go
type StatusItem struct {
	ID, Text, Role string
	Priority       int
}
```

## StatusLayout

```go
type StatusLayout struct {
	Runs    []LineRun
	Omitted int
}

func StatusLine(items []StatusItem, width int) StatusLayout
    StatusLine keeps high priority entries first and lower priority entries
    whole. Tiny widths preserve the highest priority cue before an omission
    counter.
```

## StatusView

```go
type StatusView struct {
	*tview.Box

	Omitted int
	// Has unexported fields.
}

func NewStatusView(items []StatusItem, palette Palette) (*StatusView, error)

func (v *StatusView) Draw(screen tcell.Screen)

func (v *StatusView) SetItems(items []StatusItem) error

func (v *StatusView) SetPalette(palette Palette) error
```

## Style

```go
type Style = compatterminal.Style
    Style preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Style = native.Style
```

## StyleChildren

```go
type StyleChildren = widgets.StyleChildren
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package widgets // import "github.com/leechis7/tuivory/go/internal/widgets"

type StyleChildren interface{ StyleChildren() []tview.Primitive }
    StyleChildren lets host wrappers expose children without importing app
    types.
```

## Styler

```go
type Styler = widgets.Styler
    Aliases keep state and method signatures usable without subpackage imports.

func New(theme, profile string) (Styler, error)
    New creates a widget styler for an explicit theme and color profile.

// Public alias: underlying declaration and methods.
package widgets // import "github.com/leechis7/tuivory/go/internal/widgets"

type Styler struct{ Styles style.Styles }
    Styler is a value; create a new one and reapply it when switching themes.

func New(theme, profile string) (Styler, error)

func (s Styler) Apply(roles Roles, roots ...tview.Primitive)
    Apply recolors existing widgets, including hidden Pages and Form children.
    It does not rebuild widgets or change values, selection, focus, or scroll.
    Rich grids, tabs and footer buttons should be reapplied with their
    specialized methods afterward, since the host owns their state.

func (s Styler) Box(box *tview.Box, background, foreground tcell.Color)

func (s Styler) Button(button *tview.Button)

func (s Styler) Checkbox(box *tview.Checkbox)

func (s Styler) Choice(field *Choice)

func (s Styler) Comparison(table *tview.Table, currentColumn int, section func(row int) bool)
    Comparison styles a header/current-column/section table, such as the
    original keymap comparison. Column 0 is the label column. Section rows are
    host-defined.

func (s Styler) DropDown(field *tview.DropDown)

func (s Styler) Editor(editor *tview.TextArea)

func (s Styler) FooterButton(button *tview.Button)

func (s Styler) Form(form *tview.Form)
    Form owns the form items' DrawFunc hooks to reapply styles after tview's
    per-draw attributes. Apply before installing custom hooks, or use Input etc.

func (s Styler) Grid(table *tview.Table, state func(row, col int) style.CellState)
    Grid styles data only; hit testing, gutter geometry and app data stay in
    the host. state is called for body cells and must be safe for the displayed
    coordinates.

func (s Styler) Input(field *tview.InputField)

func (s Styler) List(list *tview.List)

func (s Styler) Modal(primitive tview.Primitive)

func (s Styler) RefreshBorders(roots ...tview.Primitive)
    RefreshBorders uses each widget's current focus and actual background. Call
    after focus changes; it does not install or replace host event handlers.

func (s Styler) Tab(button *tview.Button, active bool)

func (s Styler) Table(table *tview.Table)
    Table styles a simple data table on the canvas.

    Deprecated: Use TableOn(table, tuivory.Canvas), which preserves the same
    styling.

func (s Styler) TableOn(table *tview.Table, surface style.Surface)

func (s Styler) Text(view *tview.TextView, surface style.Surface, role style.TextRole)

func (s Styler) Tree(tree *tview.TreeView, roles map[*tview.TreeNode]style.TextRole)
    Tree reads semantic node roles from the host; labels never determine a role.
```

## Styles

```go
type Styles = style.Styles
    Aliases keep state and method signatures usable without subpackage imports.

func NewStyles(theme, profile string) (Styles, error)
    NewStyles resolves colors and state styles without creating widgets.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type Styles struct {
	Colors
	Selection, SelectionFG, Edited, EditedFG, Disabled, Focus tcell.Color
	// Has unexported fields.
}

func NewStyles(theme, profile string) (Styles, error)
    NewStyles resolves LazyOra-derived defaults independently of any screen or
    app.

func (s Styles) BorderStyle(focused bool, background tcell.Color) tcell.Style

func (s Styles) ButtonFocusStyle() tcell.Style

func (s Styles) ButtonStyle() tcell.Style

func (s Styles) ComparisonHeaderStyle(current bool) tcell.Style
    ComparisonHeaderStyle is the generic selected-column header used in
    LazyOra's keymap comparison. Headers share the panel background so column
    separators remain visible; the current column uses accent text and an
    underline. The host supplies which column is current.

func (s Styles) DisabledStyle() tcell.Style

func (s Styles) DropDownStyle() tcell.Style

func (s Styles) EditedStyle() tcell.Style

func (s Styles) EditorStyle() tcell.Style

func (s Styles) FieldStyle() tcell.Style
    FieldStyle returns the field text style.

    Deprecated: Use TextStyle(Field, Body), which has the same colors and
    attributes.

func (s Styles) FooterButtonStyle() tcell.Style
    FooterButtonStyle returns the footer text style.

    Deprecated: Use TextStyle(Footer, Body), which has the same colors and
    attributes.

func (s Styles) GridActiveStyle(focused, edited bool) tcell.Style

func (s Styles) GridCellStyle(state CellState) tcell.Style
    GridCellStyle retains LazyOra's composition: stripe, current row,
    null, edited, then range selection. State markers remain the host's
    responsibility.

func (s Styles) GridColors() GridColors

func (s Styles) GridDividerColor() tcell.Color

func (s Styles) GridGutterStyle() tcell.Style

func (s Styles) GridHeaderStyle(active bool) tcell.Style

func (s Styles) GridStatusStyle() tcell.Style

func (s Styles) PopupBackdrop(base tcell.Style, limited bool) tcell.Style
    PopupBackdrop preserves the original attributes and the original
    limited-mode override; limited is an explicit host preference, separate from
    color count.

func (s Styles) PopupCardStyle() tcell.Style
    PopupCardStyle returns panel body text style.

    Deprecated: Use TextStyle(Panel, Body), which returns the same style.

func (s Styles) PopupShadowStyle() tcell.Style

func (s Styles) Profile() string

func (s Styles) SelectionStyle() tcell.Style

func (s Styles) SplitterStyle() tcell.Style
    SplitterStyle uses muted text on the canvas; button fills can match the
    canvas.

func (s Styles) SurfaceColor(surface Surface) tcell.Color

func (s Styles) SurfaceText(surface Surface) tcell.Color

func (s Styles) SyntaxStyle(kind SyntaxKind, base tcell.Style) tcell.Style

func (s Styles) TabStyle(active bool) tcell.Style

func (s Styles) TextColor(role TextRole) tcell.Color

func (s Styles) TextStyle(surface Surface, role TextRole) tcell.Style

func (s Styles) Theme() string
```

## Surface

```go
type Surface = style.Surface
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type Surface uint8

const (
	Canvas Surface = iota
	Panel
	Field
	Footer
	Editor
)
```

## SurfaceView

```go
type SurfaceView = PanelView
    SurfaceView is an opaque, borderless child container. The assigned rectangle
    is filled before the child is drawn. Hosts still choose placement and
    actions.

func NewSurfaceView(child tview.Primitive, palette Palette) (*SurfaceView, error)
```

## SyntaxAnalysis

```go
type SyntaxAnalysis = highlight.Analysis

// Public alias: underlying declaration and methods.
package highlight // import "github.com/leechis7/tuivory/go/internal/highlight"

type Analysis struct {
	Source   string  `json:"source"`
	Language string  `json:"language"`
	Dialect  string  `json:"dialect"`
	Tokens   []Token `json:"tokens"`
}
    Analysis retains the exact source so stale results cannot style another
    edit.

func (a Analysis) Validate(text string) error
```

## SyntaxAnalyzer

```go
type SyntaxAnalyzer = highlight.Analyzer

func NewSQLAnalyzer() SyntaxAnalyzer
    NewSQLAnalyzer opts into the built-in Oracle SQL/PLSQL highlighting lexer.
    It has no runtime, database, native or execution-safety dependency.

// Public alias: underlying declaration and methods.
package highlight // import "github.com/leechis7/tuivory/go/internal/highlight"

type Analyzer interface {
	AnalyzeSyntax(string, Request) (Analysis, error)
}
```

## SyntaxAnalyzerFunc

```go
type SyntaxAnalyzerFunc = highlight.AnalyzerFunc

// Public alias: underlying declaration and methods.
package highlight // import "github.com/leechis7/tuivory/go/internal/highlight"

type AnalyzerFunc func(string, Request) (Analysis, error)

func (f AnalyzerFunc) AnalyzeSyntax(text string, r Request) (Analysis, error)
```

## SyntaxKind

```go
type SyntaxKind = style.SyntaxKind
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type SyntaxKind uint8
    SyntaxKind adapts supplied or host highlighting tokens to existing colors.
    Optional source tokenizers are separate from this renderer and never execute
    code.

const (
	SyntaxKeyword SyntaxKind = iota + 1
	SyntaxFunction
	SyntaxType
	SyntaxString
	SyntaxNumber
	SyntaxComment
	SyntaxParameter
)
```

## SyntaxRequest

```go
type SyntaxRequest = highlight.Request

// Public alias: underlying declaration and methods.
package highlight // import "github.com/leechis7/tuivory/go/internal/highlight"

type Request struct {
	Language string `json:"language"`
	Dialect  string `json:"dialect"`
}
```

## SyntaxSpan

```go
type SyntaxSpan struct {
	Start, End int
	Role       string
}
    SyntaxSpan offsets are grapheme indices in the original text, never bytes.

func ParseMarkup(markup string) (string, []SyntaxSpan, error)
    ParseMarkup is an explicit opt-in to [role]text[/] styling. [[ escapes [.
    It returns plain logical text and grapheme spans; ordinary SetText/Layout
    never interprets markup. Unknown/unbalanced tags return an error atomically.
```

## SyntaxToken

```go
type SyntaxToken = highlight.Token

// Public alias: underlying declaration and methods.
package highlight // import "github.com/leechis7/tuivory/go/internal/highlight"

type Token struct {
	Start int    `json:"start"`
	End   int    `json:"end"`
	Role  string `json:"role"`
}
    Token is a half-open range in original UTF-8 bytes, never display cells.
```

## TabAction

```go
type TabAction uint8

const (
	TabPrevious TabAction = iota
	TabNext
	TabFirst
	TabLast
	TabActivate
	TabClose
)
```

## TabCell

```go
type TabCell struct {
	ID, Text                  string
	Start, Width              int
	Active, Focused, Disabled bool
}
```

## TabEvent

```go
type TabEvent struct{ Kind, ID string }
```

## TabItem

```go
type TabItem struct {
	ID, Title                  string
	Edited, Closable, Disabled bool
}
```

## TabLayout

```go
type TabLayout struct {
	Cells          []TabCell
	Previous, Next bool
}
```

## TabState

```go
type TabState struct {
	Active, Focused string
	First           int
}
```

## TabView

```go
type TabView struct {
	*tview.Box

	OnEvent     func(TabEvent)
	Drag        *DragState
	DragOptions DragOptions
	CanDrop     func(DropRequest) bool
	OnDrop      func(DropRequest)
	ASCII       bool
	// Has unexported fields.
}

func NewTabView(tabs *Tabs, state *TabState, palette Palette) (*TabView, error)

func (v *TabView) Blur()

func (v *TabView) CancelPointer()

func (v *TabView) Draw(screen tcell.Screen)

func (v *TabView) InputHandler() func(*tcell.EventKey, func(tview.Primitive))

func (v *TabView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *TabView) SetPalette(palette Palette) error

func (v *TabView) SetRect(x, y, w, h int)

func (v *TabView) SetTabs(tabs *Tabs) error
```

## Table

```go
type Table = compatui.Table
    Table preserves the compatibility type and its methods.

func NewTable() *Table
    NewTable forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Table = native.Table

func NewTable() *Table
    NewTable forwards to the pinned backend without changing behavior.
```

## TableCell

```go
type TableCell = compatui.TableCell
    TableCell preserves the compatibility type and its methods.

func NewTableCell(text string) *TableCell
    NewTableCell forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TableCell = native.TableCell

func NewTableCell(text string) *TableCell
    NewTableCell forwards to the pinned backend without changing behavior.
```

## TableContent

```go
type TableContent = compatui.TableContent
    TableContent preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TableContent = native.TableContent
```

## TableContentReadOnly

```go
type TableContentReadOnly = compatui.TableContentReadOnly
    TableContentReadOnly preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TableContentReadOnly = native.TableContentReadOnly
```

## Tabs

```go
type Tabs struct {
	// Has unexported fields.
}

func NewTabs(items []TabItem) (*Tabs, error)

func (t *Tabs) ApplyDrop(r DropRequest) (*Tabs, error)
    ApplyDrop returns a new model after host approval. The original stays
    intact.

func (t *Tabs) Click(s *TabState, column, width int) TabEvent
    Click requests closing only on the x marker; removal/unsaved confirmation is
    a host decision. Overflow arrows move focus without changing the active tab.

func (t *Tabs) Drag(s *TabState, d *DragState, p DragPointer, o DragOptions, allow func(DropRequest) bool) *DropRequest
    Drag accepts down/move/up/cancel in inner-viewport cell coordinates.
    Capture all move/up events after down, including outside coordinates.
    Up rechecks policy.

func (t *Tabs) DragLayout(s *TabState, d *DragState, width int) TabLayout
    DragLayout uses an independent preview viewport, retaining actual
    focus/scroll.

func (t *Tabs) Handle(s *TabState, action TabAction) TabEvent

func (t *Tabs) Items() []TabItem

func (t *Tabs) KeyboardDrop(s *TabState, move DragMove, o DragOptions, allow func(DropRequest) bool) (DropRequest, error)

func (t *Tabs) Layout(s *TabState, width int) TabLayout

func (t *Tabs) Reconcile(s *TabState)

func (t *Tabs) RequestDrop(source, target string, pos DropPosition, o DragOptions, allow func(DropRequest) bool) (DropRequest, error)
```

## Terminfo

```go
type Terminfo = compatterminal.Terminfo
    Terminfo preserves the compatibility type and its methods.

func LookupTerminfo(name string) (ti *Terminfo, e error)
    LookupTerminfo forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Terminfo = terminfo.Terminfo
    Terminfo and Encoding keep optional screen/encoding setup SDK-import-only.
```

## TextArea

```go
type TextArea = compatui.TextArea
    TextArea preserves the compatibility type and its methods.

func NewTextArea() *TextArea
    NewTextArea forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TextArea = native.TextArea

func NewTextArea() *TextArea
    NewTextArea forwards to the pinned backend without changing behavior.
```

## TextBuffer

```go
type TextBuffer struct {
	Cursor, Anchor     int
	State              ControlState
	Secret, SingleLine bool
	// Has unexported fields.
}
    TextBuffer uses extended grapheme indices, including newlines, for
    selection. Text is retrieved explicitly. Secret buffers never expose copy
    requests or plaintext through formatting/JSON. History retains at most 128
    edits in memory.

func NewTextBuffer(text string) *TextBuffer

func (b *TextBuffer) CursorByte() int

func (b *TextBuffer) Format(s fmt.State, _ rune)

func (b *TextBuffer) Handle(action, text string) TextEvent

func (b *TextBuffer) MarshalJSON() ([]byte, error)

func (b *TextBuffer) ReplaceBytes(start, end int, text string) (TextEvent, error)
    ReplaceBytes is a literal programmatic edit with undo/redo. It does not
    normalize newlines, inject tags or clear history like SetText does.

func (b *TextBuffer) Select(anchor, cursor int)

func (b *TextBuffer) SelectBytes(anchor, cursor int) error
    SelectBytes uses exact original UTF-8/grapheme boundaries and preserves
    state on error. Anchor/cursor direction is retained; raw offsets are not
    cell widths.

func (b *TextBuffer) Selection() (int, int)

func (b *TextBuffer) SelectionBytes() (start, end int)

func (b *TextBuffer) SetText(text string)

func (b *TextBuffer) String() string

func (b *TextBuffer) Text() string
```

## TextDocument

```go
type TextDocument struct {
	Buffer                   *TextBuffer
	Wrap, LineNumbers, ASCII bool
	ScrollX, ScrollY         int
	Syntax                   []SyntaxSpan

	// Has unexported fields.
}

func NewEditor(text string) *TextDocument

func NewTextView(text string) *TextDocument

func (d TextDocument) Format(s fmt.State, _ rune)
    Format keeps analyzer/search source caches out of diagnostics, particularly
    when a host switches an existing document into secret mode.

func (d *TextDocument) Handle(action, text string) TextEvent
    Handle adds viewport scrolling; copy/cut are host clipboard requests.

func (d *TextDocument) Layout(width, height int) []ComponentLine
    Layout renders literal text; markup is not inferred. Call SetText to replace
    data and provide syntax roles separately or attach an optional analyzer.
    Clipboard, filesystem, database execution and safety policy remain outside
    it.

func (d *TextDocument) Point(x, y, width, height int, extend bool)
    Point hit-tests a cell coordinate relative to the content viewport. Extend
    keeps the selection anchor for a captured drag, even outside the viewport.

func (d *TextDocument) RefreshSyntax() error
    RefreshSyntax analyzes changed source only; scrolling/theme changes reuse
    it. Failure clears stale highlighting and remains observable through
    SyntaxError.

func (d *TextDocument) RevealCursor()

func (d *TextDocument) SetByteSyntax(spans []ByteSyntaxSpan) error
    SetByteSyntax adapts host lexer ranges without copying a backend editor
    fork. Invalid ranges/roles leave the previous syntax configuration
    unchanged.

func (d *TextDocument) SetMarkup(markup string) error

func (d *TextDocument) SetSearchMatches(matches []TextRange) error
    SetSearchMatches applies host search results without changing
    syntax/editing. They expire when source changes. Priority: disabled >
    selection > search > syntax.

func (d *TextDocument) SetSyntax(spans []SyntaxSpan) error

func (d *TextDocument) SetSyntaxAnalysis(a SyntaxAnalysis) error
    SetSyntaxAnalysis atomically applies a source-tagged result, including
    results computed by a host worker, and switches from automatic to supplied
    analysis.

func (d *TextDocument) SetSyntaxAnalyzer(analyzer SyntaxAnalyzer, request SyntaxRequest) error
    SetSyntaxAnalyzer attaches optional analysis without changing editing state.
    Nil detaches analysis. Invalid initial results preserve the prior binding.

func (d *TextDocument) SetText(text string)

func (d *TextDocument) SyntaxError() error
```

## TextEvent

```go
type TextEvent struct{ Kind, Text string }
    TextEvent carries requests only. Text is populated only for non-secret
    copy/cut.
```

## TextRange

```go
type TextRange struct{ Start, End int }
    TextRange uses original grapheme indices, not UTF-8 bytes or display cells.
```

## TextRole

```go
type TextRole = style.TextRole
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package style // import "github.com/leechis7/tuivory/go/internal/style"

type TextRole uint8

const (
	Body TextRole = iota
	Hint
	Accent
	Warning
)
```

## TextViewWriter

```go
type TextViewWriter = compatui.TextViewWriter
    TextViewWriter preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TextViewWriter = native.TextViewWriter
```

## TokenDocument

```go
type TokenDocument = tokens.Document
    Aliases keep state and method signatures usable without subpackage imports.

func CandidateTokens() (*TokenDocument, error)
    CandidateTokens loads the shared draft JSON candidate, which is distinct
    from the actual LazyOra-derived styles returned by New and NewStyles.

func ParseTokens(data []byte) (*TokenDocument, error)
    ParseTokens validates a complete language-neutral token document.

// Public alias: underlying declaration and methods.
package tokens // import "github.com/leechis7/tuivory/go/internal/tokens"

type Document struct {
	Format   string             `json:"format"`
	Roles    []string           `json:"roles"`
	Palettes map[string]Palette `json:"palettes"`
}

func Candidate() (*Document, error)
    Candidate returns a fresh document so one caller cannot mutate another's
    theme.

func Parse(data []byte) (*Document, error)
    Parse validates a complete document. It performs no terminal or filesystem
    I/O.

func (d *Document) Palette(theme, profile string) (Palette, error)
    Palette resolves an explicit theme/profile pair. Detection belongs to the
    host.
```

## TokenPair

```go
type TokenPair = tokens.Pair
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package tokens // import "github.com/leechis7/tuivory/go/internal/tokens"

type Pair struct {
	Foreground          string `json:"foreground"`
	Background          string `json:"background"`
	ReferenceForeground string `json:"referenceForeground"`
	ReferenceBackground string `json:"referenceBackground"`
	FontWeight          string `json:"fontWeight"`
}
    Pair keeps terminal indices separate from their reference RGB values.
```

## TokenPalette

```go
type TokenPalette = tokens.Palette
    Aliases keep state and method signatures usable without subpackage imports.

// Public alias: underlying declaration and methods.
package tokens // import "github.com/leechis7/tuivory/go/internal/tokens"

type Palette map[string]Pair
```

## Track

```go
type Track struct{ Min, Max, Fixed, Weight int }
    Track constraints are terminal cells; Max=0 means unbounded. Fixed>0
    overrides weight. On tiny screens minimums shrink in declaration order.
```

## Tree

```go
type Tree struct {
	// Has unexported fields.
}

func NewTree(nodes []TreeNode) (*Tree, error)

func (t *Tree) ApplyDrop(r DropRequest) (*Tree, error)

func (t *Tree) Click(s *TreeState, column, row, height int) TreeEvent
    Click coordinates are relative to the inner tree viewport.

func (t *Tree) Drag(s *TreeState, d *DragState, p DragPointer, o DragOptions, allow func(DropRequest) bool) *DropRequest

func (t *Tree) DragRows(s *TreeState, d *DragState, height int) ([]TreeRow, int)
    DragRows exposes temporary scroll/expansion without modifying TreeState.

func (t *Tree) Handle(s *TreeState, action TreeAction, height int) TreeEvent

func (t *Tree) KeyboardDrop(s *TreeState, move DragMove, o DragOptions, allow func(DropRequest) bool) (DropRequest, error)

func (t *Tree) Nodes() []TreeNode

func (t *Tree) Reconcile(s *TreeState, height int) []TreeRow
    Reconcile retains stable IDs after data changes; a hidden selection moves to
    its nearest visible ancestor. Removed selections fall back to the first row.

func (t *Tree) RequestDrop(source, target string, pos DropPosition, o DragOptions, allow func(DropRequest) bool) (DropRequest, error)

func (t *Tree) Visible(s *TreeState) []TreeRow
```

## TreeAction

```go
type TreeAction uint8

const (
	TreeUp TreeAction = iota
	TreeDown
	TreeLeft
	TreeRight
	TreeToggle
	TreeActivate
	TreeHome
	TreeEnd
	TreePageUp
	TreePageDown
	TreePanLeft
	TreePanRight
)
```

## TreeEvent

```go
type TreeEvent struct{ Kind, ID string }
    TreeEvent describes an application action; the library never loads data.
    Kind is "select", "expand", "collapse", "activate", or empty for no action.
```

## TreeNode

```go
type TreeNode struct {
	ID, Parent, Name, Secondary, Icon, ASCIIIcon string
	Count                                        *uint64
	Branch                                       bool
}
    TreeNode is application-supplied data. Parents must precede children; IDs
    are unique and stable across replacement. Branch permits unloaded children.
```

## TreeRow

```go
type TreeRow struct {
	Node  TreeNode
	Depth int
}
```

## TreeState

```go
type TreeState struct {
	Selected           string
	Expanded           map[string]bool
	Scroll, Horizontal int
}
    TreeState is owned by the host, independently of palette or input focus.
```

## TreeView

```go
type TreeView struct {
	*tview.Box

	ASCII       bool
	OnEvent     func(TreeEvent)
	Drag        *DragState
	DragOptions DragOptions
	CanDrop     func(DropRequest) bool
	OnDrop      func(DropRequest)
	// Has unexported fields.
}
    TreeView adapts the shared model to tview, preserving the host's TreeState.
    SetPalette changes styles only. It does not replace input/focus callbacks.

func NewTreeView(tree *Tree, state *TreeState, palette Palette) (*TreeView, error)

func (v *TreeView) Blur()

func (v *TreeView) CancelPointer()

func (v *TreeView) Draw(screen tcell.Screen)

func (v *TreeView) InputHandler() func(*tcell.EventKey, func(tview.Primitive))

func (v *TreeView) MouseHandler() func(tview.MouseAction, *tcell.EventMouse, func(tview.Primitive)) (bool, tview.Primitive)

func (v *TreeView) SetPalette(palette Palette) error

func (v *TreeView) SetRect(x, y, w, h int)

func (v *TreeView) SetTree(tree *Tree) error
```

## Tty

```go
type Tty = compatterminal.Tty
    Tty preserves the compatibility type and its methods.

func NewDevTty() (Tty, error)
    NewDevTty forwards to the SDK compatibility API.

func NewDevTtyFromDev(dev string) (Tty, error)
    NewDevTtyFromDev forwards to the SDK compatibility API.

func NewStdIoTty() (Tty, error)
    NewStdIoTty forwards to the SDK compatibility API.

func PreserveCursorTty(tty Tty) Tty
    PreserveCursorTty filters backend cursor-shape and blink changes, including
    default DECSCUSR and terminfo ?12h/l. Position and visibility remain intact.
    Use NewCursorScreen for a ready-to-use screen; no terminal settings are
    forced.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type Tty = native.Tty

func NewDevTty() (Tty, error)
    NewDevTty forwards to the pinned backend without changing behavior.

func NewDevTtyFromDev(dev string) (Tty, error)
    NewDevTtyFromDev forwards to the pinned backend without changing behavior.

func NewStdIoTty() (Tty, error)
    NewStdIoTty forwards to the pinned backend without changing behavior.
```

## UnderlineStyle

```go
type UnderlineStyle = compatterminal.UnderlineStyle
    UnderlineStyle preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type UnderlineStyle = native.UnderlineStyle
```

## WidgetButton

```go
type WidgetButton = compatui.Button
    WidgetButton preserves the compatibility type and its methods.

func NewWidgetButton(label string) *WidgetButton
    NewWidgetButton forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Button = native.Button

func NewButton(label string) *Button
    NewButton forwards to the pinned backend without changing behavior.
```

## WidgetForm

```go
type WidgetForm = compatui.Form
    WidgetForm preserves the compatibility type and its methods.

func NewWidgetForm() *WidgetForm
    NewWidgetForm forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Form = native.Form

func NewForm() *Form
    NewForm forwards to the pinned backend without changing behavior.
```

## WidgetGrid

```go
type WidgetGrid = compatui.Grid
    WidgetGrid preserves the compatibility type and its methods.

func NewWidgetGrid() *WidgetGrid
    NewWidgetGrid forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Grid = native.Grid

func NewGrid() *Grid
    NewGrid forwards to the pinned backend without changing behavior.
```

## WidgetList

```go
type WidgetList = compatui.List
    WidgetList preserves the compatibility type and its methods.

func NewWidgetList() *WidgetList
    NewWidgetList forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type List = native.List

func NewList() *List
    NewList forwards to the pinned backend without changing behavior.
```

## WidgetTextView

```go
type WidgetTextView = compatui.TextView
    WidgetTextView preserves the compatibility type and its methods.

func NewWidgetTextView() *WidgetTextView
    NewWidgetTextView forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TextView = native.TextView

func NewTextView() *TextView
    NewTextView forwards to the pinned backend without changing behavior.
```

## WidgetTheme

```go
type WidgetTheme = compatui.Theme
    WidgetTheme preserves the compatibility type and its methods.

func GetWidgetStyles() WidgetTheme
    GetWidgetStyles forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type Theme = native.Theme

func GetStyles() Theme
```

## WidgetTreeNode

```go
type WidgetTreeNode = compatui.TreeNode
    WidgetTreeNode preserves the compatibility type and its methods.

func NewWidgetTreeNode(text string) *WidgetTreeNode
    NewWidgetTreeNode forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TreeNode = native.TreeNode

func NewTreeNode(text string) *TreeNode
    NewTreeNode forwards to the pinned backend without changing behavior.
```

## WidgetTreeView

```go
type WidgetTreeView = compatui.TreeView
    WidgetTreeView preserves the compatibility type and its methods.

func NewWidgetTreeView() *WidgetTreeView
    NewWidgetTreeView forwards to the SDK compatibility API.

// Public alias: underlying declaration and methods.
package ui // import "github.com/leechis7/tuivory/go/ui"

type TreeView = native.TreeView

func NewTreeView() *TreeView
    NewTreeView forwards to the pinned backend without changing behavior.
```

## WindowSize

```go
type WindowSize = compatterminal.WindowSize
    WindowSize preserves the compatibility type and its methods.

// Public alias: underlying declaration and methods.
package terminal // import "github.com/leechis7/tuivory/go/terminal"

type WindowSize = native.WindowSize
```

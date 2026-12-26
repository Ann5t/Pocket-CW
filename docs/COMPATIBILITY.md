# fx-999CN CW 手册复验

本次测试使用 Pocket CW `0.2.0-preview.3`。复验以卡西欧 [fx-991CN CW / fx-999CN CW 中文操作指南](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/index.html) 中适用于 fx-999CN CW 的章节为准。使用方法见[按键示例](USAGE.md)，测试命令见[构建与验证](BUILD.md)。

**从旧版更新后，请按原题重新输入涉及 ℏ、科学记数、长整数或方程求解的计算。** 旧版可能把 ℏ 的指数丢掉，把除数后面的 `×10ⁿ` 错当成除数的一部分，或者把求解初值写入已知变量。更新不会重算旧答案，也无法推断某个变量原本是多少。

## 先查容易悄悄算错的地方

以下结果在默认数学输入、数学输出和度数模式下复测。写明其他设置的项目需先切换设置。每一行从独立的初始状态开始。

- **[科学记数](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/basic_calculations/powers_power_roots_and_reciprocals.html)**　`6 ÷ 2 ×10ⁿ 3 EXE` 得 3000。改用负三次方得 3/1000。分别用专用键和显式乘 10 的幂重做，结果一致。给除数加括号后，6 ÷ (2 × 10³) 得 3/1000。

- **[科学常数](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/advanced_calculations/scientific_constants.html)**　ℏ 显示 1.054571818 × 10⁻³⁴。取真空波长 532 nm，分别计算 hc/λ 与 ℏ × (2πc/λ)，均为 3.733920784 × 10⁻¹⁹ J。

- **[范围与精度](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/technical_information/calculation_ranges.html)**　输入 1 后跟 45 个零得 10⁴⁵，跟 99 个零得 10⁹⁹，跟 100 个零报数学错误。1 + 10⁻²² − 1 保留 10⁻²²，1 + 10⁻²³ − 1 得 0。

- **[求解方程](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/equation_calculations.html)**　示例 5，先存 B = 4，再求 x² − B/2 = 0。选 x，以 1 为初值执行，得 1.414213562，L−R 显示 0。回读 B 仍为 4。返回重新选择时保留初值 1。x² + 1 = 0 在实数求解器中出现继续或退出的选项。

- **[运算验证](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_verify/using_verify_with_the_calculate_app.html)**　5 ≤ 6 ≥ 4 和 4 < 6 ≠ 8 都报语法错误。验证真、假后关闭验证，分别调出 Ans 得 1、0。

- **[多语句](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/advanced_calculations/multistatement_store.html)**　停留在第一条结果时，后续赋值尚未生效。继续执行才会更改相应变量。

- **[函数与分析](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/advanced_calculations/function_analysis.html)**　弧度模式下在 π/2 求 sin(x) 的导数得 0。很小的非零斜率另作对照。5.5 ÷R 2 得商 2、余数 1.5，Ans 只存 2。

- **[坐标换算](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/advanced_calculations/angle_unit.html)**　Rec(−2,45) 报数学错误。改用百分度，Pol(0,1) 的角度为 100。

## 12 个应用的操作和结果

- **[计算](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/inputting_expressions_and_values/inputting_an_expression_using_natural_textbook_format.html)**　把 1 + 7/6 中已有的分数包进根号，得到 (6+√42)/6。误输 `14 ÷ 0 × 2 EXE`，按 `OK ← 1 EXE` 得 14/5。线性输入的 32 开五次方得 2。手动化简 234/678 先得 117/339，指定因数 3 得 78/226。

- **[统计](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/statistical_calculations.html)**　录入双变量时可按示例从末行转到另一列首行，重选同类型保留数据。检查频数、翻页和切换回归类型。单变量样例 n = 20、Σx = 119、均值 5.95、中位数 6.5。双变量样例 Σxy = 30.96。

- **[分布](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/distribution_calculations.html)**　返回同类列表仍可修改数据。检查共享参数、超范围行的错误提示和参数范围。正态密度在 x = 36、μ = 35、σ = 2 时为 0.1760326634。

- **[数据表格](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/using_spreadsheet.html)**　输入 11 位常数，引用它复算以检查是否按 10 位有效数字存入。检查默认填充范围、相对和绝对引用、越界粘贴显示问号、自动计算关闭后的手动重算。

- **[函数表格](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/creating_a_number_table.html)**　双函数范围超出 30 行时提示修改。改成 1 至 30、步长 1，f(x) = x²，末行 900，变量 x 为 30。验证答错停在原行，不能把未答或答错的格子作为正确答案存入变量。可以单独删除 f/g 列内容。

- **[方程](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/equation_calculations.html)**　2x² + 3x + 4 = 0 的第一根是 (−3+√23 i)/4，转极坐标得 √2∠122.0277601°。另验二至四次多项式、二至四元线性方程组、重根和极值。

- **[不等式](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/inequality_calculations.html)**　检查二至四次的区间、端点开闭、孤立点和全体实数。例 (x²−1)² ≤ 0 仅取 −1、1。数学输出把两个端点分开排版。

- **[复数](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/complex_number_calculations.html)**　非实数可存入普通变量并读回。i 的 9,999,999,999 次方得 −i。非实数参与大小比较报错。

- **[基数](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/base-n_calculations.html)**　十六进制 1F + 1 得 00000020。字母数字与变量分开处理。二进制结果补足 32 位，按四位分组并换行。十六进制的 −1 为 FFFFFFFF。

- **[矩阵](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/matrix_calculations.html)**　逆矩阵结果可逐项选中、存入变量，也可整表赋值。换应用清除 MatAns。另验行列式与奇异矩阵。

- **[向量](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/vector_calculations.html)**　VctAns 按列显示，逐项选择与赋值，换应用清除临时答案。另验点积、叉积及二维向量相加得 (4,6)。

- **[比例](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/ratio.html)**　两种未知量位置各测三个零系数，共六种情形全部报数学错误。正常输入 3∶8 = X∶12 得 9/2。

## 第二轮发现的遗漏

第一轮回放只检查了方程验证能否显示 True。继续按[方程示例 6](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/using_calculator_apps/equation_calculations.html)操作，发现答对后不能选择「确认解」，选错解数时也无法逐级返回。此外，切换 English 后还有四处提示混有中文。本版重新修正并复测了以下流程。

1. 输入 x² + 2x − 2 = 0，开启运算验证，故意选一个解并输入 0，结果为 False。按返回可重填，再按返回可重新选择解数。
2. 选择两个解，输入 −1+√3 和 −1−√3。确认执行后得到 True，选择「返回方程」可在原系数表继续验证。
3. 选择最小值，输入 (−1, −3)，得到 True。选择「确认解」，依次读到两个根和最小值的两个坐标。回到系数表后，运算验证仍然开启。
4. 在 English 下再走一次错误重试、填写两根、确认和翻页。打开函数表格验证的编辑菜单，检查「删除f/g列」的英文显示。

其他屏幕检查包括[主屏幕和菜单方向](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/before_using_the_calculator/getting_started.html)、[设置](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/calculator_apps_and_menus/using_the_settings_menu.html)、[历史与重放](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/basic_calculations/calculation_history.html)和[错误恢复](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/technical_information/errors.html)。主屏每页 3 列 2 行，长算式与历史有方向指示。线性输入的普通字体和小字体分别最多显示 4 行和 6 行。全部初始化保留语言和对比度。

还检查了数值相等时的显示差异。99√999 显示 3129.089165，[质因数分解](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/changing_calculation_result_format/prime_factorization.html) 2036162 显示 2×(1018081)，[工程记数](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/changing_calculation_result_format/engineering_notation.html)可从 1.024M 切换到 1024k。线性输入的 5 cm 换算成英寸显示 1.968503937。

## 如何复查

- [内核与按键回归](../crates/calc/tests/compatibility.rs)会检查光标、存储内容、菜单和报错后的状态。[数字对照表](../crates/calc/tests/number_cases.txt)包含 145 组、244 项数字检查。用 47 个 [CODATA 2018](https://physics.nist.gov/cuu/Constants/ArchiveASCII/allascii_2018.txt) 常数、20 组[单位换算](https://support.casio.com/global/cn/calc/manual/fx-991CNCW_999CNCW_cn/advanced_calculations/unit_conversions.html)的正向和往返、11 个工程前缀、36 组分布、7 种回归的正反向估计，以及 24 组指数各 4 种输入作比较。往返只能检验方向是否互逆。
- [跨端按键表](../tests/manual-keys.txt)共 36 个检查点。Rust + Slint、Android、鸿蒙桥接、鸿蒙预览和离线版都使用同一份按键表。[12 个应用的预览路径](../tests/preview.txt)包含表格越界、更正输入、病态方程和振荡积分等反例。按键测试会重置计算器内容，请用独立测试环境。
- 另用原生界面和离线版各回放 364 组操作，每端 11,930 次输入，交叉比对 1,391 处读数。两端共用内核，逐项相符只能说明实现一致。结果是否符合手册还要分别检查参考答案、公式、屏幕和后续操作。

### 各平台实测范围

- **Rust + Slint**　2,700 次触控，327 项屏幕检查，额外覆盖 15 种尺寸。

- **Android**　Android 10 模拟器全新安装，Android 15 模拟器从同签名上一版覆盖安装。各 779 次触控、77 项检查，包括离线、旋转和冷启动。

- **HarmonyOS**　桌面原生桥接 1,845 次触控、189 项检查。DevEco Previewer 全模式 744 次触控、63 张截图，另在两种密度各检查 6 张。ARM64 手机验证本版早期构建的安装、启动、正负指数、ℏ、错误纠正、求解器、复数、进制和冷启动。最终包已验证签名和覆盖安装，整套按键在预览器执行。

- **离线 HTML**　桌面 Edge 和 Chromium 断网，各 785 次触控、83 项检查，覆盖 15 种尺寸。

## 仍须实机或更多样本确认

- 未取得实体 fx-999CN CW 做逐键、逐像素和高精度比对。界面图标、字体、机身配色和英文文案为独立实现。手机增加了触控、横屏、配色切换与恢复草稿。软件标识页显示项目与版本信息，不能用于原机真伪鉴别。
- 常规表达式与寄存器按 23 位有效数字处理，数值微分、积分、迭代求根等算法保留额外中间精度。接近相消、奇点、重根时的舍入、收敛和根式选取可能与原机不同。显示 L−R 为 0 仍需结合显示精度判断。
- 本版采用国际英亩，1 acre = 4046.8564224 m²。[NIST 换算表](https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors/nist-guide-si-appendix-b8)涉及历史测量单位。手册未列出本机使用的英亩系数，尚需实体计算器读数确认。
- Android 的证据来自模拟器。鸿蒙真机未逐项复测最终包的旋转、系统返回手势与振动。设备开发签名仅适用于对应设备。公开仓库提供[鸿蒙工程和签名步骤](BUILD.md#harmonyos)。

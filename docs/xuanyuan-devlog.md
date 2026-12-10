---

## 2026-12-06 —— beta4：解密被拒的真相，与模块删除

**用户反馈「第一次密码正确，之后正确密码也报错」的定位**：
代码级追踪了整条链路（UI → Effect::Unlock → decrypt worker → keymint/gatekeeper/weaver → Rejection 映射 → 页面显示），
发现两个真问题：

1. **解密中重复提交会让整个进程退出**：`Effect::Unlock` 的忙分支写的是 `return Ok(())`，
   这个 `return` 是从 `run()` 整体返回——不是跳过这条 effect。注释里写的"黑屏重载"就是它。
   改成 `continue`（与同文件其他忙分支一致）。
2. **每个解密任务都杀 keymint 重启**，但重启后不重做 sharedsecret 协商：
   下个任务拿着上次写的凭据去找一个"换了脑子"的服务验证，正确密码也被拒。
   改成整个运行期只 pin 一次（`PINNED` 静态标志），失败时回退以便下次重试。

**另外三个**：
- 第二空间密码页残留主空间的失败文案（`Action::UnlockUser` 不清 `unlock_note`）
- 模块开关假成功（`disable` 文件 NotFound 被当成"本来就没有"）
- 时区跟随是死代码（`kept_time_zone` 无人调用，且 `persist.sys.timezone` 只在 data 分区的持久化属性里，不在 build 属性里）

**解密页改进**：拒绝原因从 toast（几秒消失）改为**常驻显示在密码框下方**，
明确区分「密码错误」与「请等待 N 秒」（weaver 的冷却计数）。recovery 日志也记录每次显示的是哪一种。

**模块管理新增删除**：详情页现在有开关 + 删除按钮，删除用文件页同款的滑动确认；
删除 `/data/adb/modules/<id>` 整个目录，`modules_update` 的待更新副本一并清除。

---

## 2026-12-11 —— beta5：同步上游 0.5.2

**上游检查方式**：`git fetch upstream` 因本地 partial clone 的 pack 损坏失败
（`8 unresolved deltas`），改用 GitHub API 直接比对。

**上游 0.5.2 的 11 个提交，逐个评估后移植 5 个**：

| 提交 | 内容 | 处置 |
| --- | --- | --- |
| `23200f3814` | 滑块按 knob 行程计算 | ✅ 移植 |
| `ab38ab32f5` | vbmeta 带 rollback index + 分区解除只读 | ✅ 移植 |
| `2691d140b1` | WLAN 冷启动 EBUSY 重试 + `[libraries]` 段 | ✅ 移植（通用部分） |
| `56453ebfa4` | Windows `is_absolute` → `has_root` | ⏭ 我们早已如此 |
| `3c4618d444` 等 4 个 | 宽屏侧边栏、平板布局 | ⏭ 架构不兼容 |
| `2691d140b1`/`6746987bd1`/`ab38ab32f5` 的机型部分 | haotian/dada/houji 配置 | ⏭ 别的机型 |
| `c003bd6c84` | preview 平板预览 | ⏭ 开发工具 |

**关键差异**：上游已把 68 万字节的 `app.rs` 拆成 28 个模块，我们仍是单文件——
所有 UI 重构类提交都无法直接落地。

**移植中的坑**：
- AVB 头的 rollback index 偏移算错了两次。按写入代码逐字段累计才确认：
  magic(4) + major(4) + minor(4) + size(8) + aux(8) + algorithm(4) = 32，
  然后循环写 10 个 u64 = 80，**索引在 112**（不是 240/248）。
- 验证 rollback index 真的生效：构建日志出现
  `rollback index 1, from the stock recovery's footer`——原厂 footer 里确实是 1。

**发布策略变化**：不再为每个小批次新建版本号。beta5 被反复更新（模块删除、审计修复、
上游同步），release 的说明与镜像同步替换。用户要求发包前先征得同意。

---
---

## 2026-12-02 —— beta3：4.0.5.0 适配、模块管理、时区跟随

**系统升级带来的变化**：
- 手机 OTA 到 OS4.0.5.0（Android 17），OTA 覆盖了两个 recovery 分区（Skyward 被冲掉）
- 从手机直接 dump 新官方 recovery（sha256 78274cfc…）作为新底包，官方服务器暂未发布 4.0.5.0 完整包
- config 的 stock 段更新；`package` 为空时校验放行（ unpublished 状态）

**新增模块管理**（参考 Magisk UI）：
- 读 /data/adb/modules/*/module.prop，名称/版本/作者 + 开关
- 开关 = disable 文件增删；staged 模块（modules_update 中）显示"下次启动生效"且不响应切换
- 点行体进详情页；真机验证 27 个模块全部读出

**时区跟随（移植上游 761cdc4）**：
- DeviceInfo.time_zone + kept_time_zone（解析 init 的 persistent_properties protobuf）
- recovery 启动：kept settings 优先，否则跟随系统

**再次踩坑（stale binary 第三次）**：
- `tail` 管道吞掉 cargo ndk 失败的 exit code → packer 用旧二进制打包。修复：全部用 `PIPESTATUS[0]` 判断
- `strings` 不支持多字节中文：验证中文字符串要用 `grep -c` 而非 `strings | grep`
- 版本号 bump 后忘记同步 WSL → 打出 beta2 串的"beta3"镜像。修复：构建脚本先 `grep ^version Cargo.toml` 打印确认

**已知新 bug**：
- Skyward recovery 运行数分钟后 USB 枚举丢失（adb 掉线、屏幕 UI 不受影响）。两次真机验证均复现。怀疑与 USB 控制器休眠或 adb 守护有关，待查

**上游 0.5.1 评估**：squash fork 无共同历史，逐提交评估移植。时区跟随已移植；backup 重构/super 整刷/Rust 1.100 重构与我们并行重构冲突，暂不移植；f00a771 的 unused_dependencies=deny 需先清掉手头的 unused 依赖才能上。

**真机验证状态**：
- ✅ 系统信息、WLAN 自动连接、weaver 解密链路、27 模块读取、版本串 beta3
- ⏳ UI 层点验（AOD 开关、文件管理、安装日志）因 USB 掉线中断


---

## 2026-11-24 —— 刷机可用性、文件管理、AOD 设置与 15 语言骨架

**刷入（最重要）**：
- update_engine 的日志**逐行上屏**，更新/刷分区/脚本三个页面都能滚动到底（TWRP 式）
- 脚本环境补齐 TWRP 约定：`BOOTMODE`、`OUTFD`、`ZIPFILE`、`TERM`、`ANDROID_ROOT`、`ANDROID_DATA`、`RECOVERY_API_VERSION`
- 普通脚本 stdout/stderr 也进安装日志（选择式脚本靠它提示音量键操作）
- **安装中的音量键**：绕过截图组合键等待、直接滚动日志；熄屏时按音量键只亮屏不改页；脚本自己的 `getevent` 照常收到原始事件（Skyward 从不 `EVIOCGRAB`）

**文件管理**：
- 排序加「大小」；升降序独立开关（顺序按钮下箭头加粗表示降序），文件夹始终在前
- 底栏新增「新建文件夹」：独立命名页 + `make_folders` 继承归属权，成功后自动刷新

**AOD**：时钟/日期/农历/电量各自独立开关；「单击亮屏」与「双击亮屏」独立开关（都依赖 panel_taps 能力位）

**语言**：15 种（Hans/Hant/En + Ja/Ko/Ru/De/Fr/Es/Pt/It/Ar/Th/Vi/Id）。**三语全翻，十二语回落英语**并在语言页标注「Nihongo (English)」式说明（Ar 因 RTL 未适配也如实声明）。locale 自动识别 15 种。翻译按编译器穷尽检查逐条补齐，不允许假支持。

**避坑（重复出现）**：PowerShell heredoc 写中文会 mojibake，git show 里正确的文本必须从文件级 UTF-8 读取；cargo 读 mtime 导致"重编了但镜像没变"——已用 `strings` 查二进制特征串兜底。

**下线**：浏览器入口（保留代码），SPA 站点需要完整引擎，另行立项。

# xuanyuan 閫傞厤寮€鍙戣褰?
灏忕背 15 Ultra锛坄xuanyuan`锛夈€佹編婀?OS 4.0.4.0锛坄OS4.0.4.0.XOACNXM`锛夌殑 Skyward 閫傞厤銆?鎸夋椂闂村€掑簭锛岃褰曞仛杩囦粈涔堛€佷负浠€涔堣繖涔堝仛銆侀獙璇佸埌鍝竴姝ャ€佽繕娆犱粈涔堛€?
---

## 2026-11-22锛堝锛夆€斺€?瑙ｅ瘑宕╂簝鐨勬牴鍥犱笌鍥為€€

**鐜拌薄**锛歚/data` 瑙ｅ瘑鍦ㄧ偣銆岃В瀵嗐€嶅悗榛戝睆閲嶅惎锛屽垎鍖轰粛鏈寕杞姐€?
**鏍瑰洜**锛堝唴鏍告棩蹇楋紝`recovery.log` 姣忔鍚姩浼氭竻绌猴紝蹇呴』鐪?`dmesg`锛夛細

```
249.504  servicemanager: Caller(pid=829, uid=1000, sid=u:r:recovery:s0)
249.893  skyward: ending key service pid 829 so it reads the installed system's version again
249.894  smcinvoke: server_release: android.hardwar server terminated
         鈫?鏃ュ織鍒版涓烘锛屼笅涓€琛屾槸 255 绉掔殑閲嶅惎
```

`pin()` 鐢?`running(KEYMINT_PROGRAM)` 鍦?`/proc` 閲屾壘 keymint 鐨?pid锛?*鎵惧埌鐨勬槸 recovery
鑷繁鐨?pid**锛岀劧鍚?`kill(pid, SIGTERM)` 鎶婅嚜宸辨潃浜嗐€?
**澶勭疆**锛?
1. 涓ら亾闃茬嚎锛歚running()` 璺宠繃鑷韩 pid锛沗pin()` 閲?`ensure!(pid != me)`
2. 鍥為€€ `6034b59`锛堝彟涓€鏉℃敮绾跨殑 `secure.rs`锛氭妸纭欢椹卞姩鍒涘缓鎸埌 loader 涔嬪墠锛夆€斺€斿畠鏀瑰畬涔嬪悗
   鎵嶅嚭鐜板穿婧冿紝鏄瑕佸珜鐤?3. **瀹炴祴锛氳В瀵嗘仮澶嶆甯?*

**椤哄甫鍙戠幇鐨勪竴涓祦绋?bug锛堝€煎緱璁帮級**锛氱敤 `tar` 浠?Windows 鍚屾婧愮爜浼?*淇濈暀鍘?mtime**锛?cargo 鐪嬪埌婧愭枃浠舵瘮浜х墿鏃у氨璺宠繃缂栬瘧锛坄Finished in 0.10s`锛夛紝浜庢槸**闀滃儚鏄棫鐨?*銆傛浘鍥犳杩炵画
涓ゆ鎶婃棫浜岃繘鍒跺埛杩涘幓鑰屼笉鑷煡銆傚凡鍦?`wsl-build.sh` 閲屽姞 `find ... -exec touch` 淇帀銆?
---

## 2026-11-22 鈥斺€?娴忚鍣細CSS銆佸浘鐗囥€佹€ц兘

**鍋氫簡浠€涔?*锛?
| 鑳藉姏 | 璇存槑 |
| --- | --- |
| CSS | 鏂版ā鍧?`skyward-ui/src/style.rs`銆傚彧璇诲奖鍝?鏂囧瓧鎬庝箞绔?鐨勫０鏄庯細`display`锛堝惈 `none`锛夈€乣font-size`锛坧x/em/rem/%锛夈€乣color`/`background`銆乣text-align`銆乣font-weight`銆佷笂涓嬮棿璺濄€備笉鍋氱骇鑱旓紙鏈€鍚庝竴鏉¤鍒欒儨锛夈€佷笉璇?`@media`銆佹病鏈夊竷灞€绠楁硶 |
| 鏍峰紡缁ф壙 | 姣忎釜鍧楀甫瀹冩墍鍦ㄥ厓绱犳爤涓婄疮鍔犲嚭鏉ョ殑鏍峰紡 |
| 鍥剧墖 | 鏂版ā鍧?`skyward-ui/src/image.rs`銆侾NG/JPEG/WebP锛屾寜瀛楄妭澶村垽鏂牸寮忥紙涓嶄俊 `Content-Type`锛夈€傚崟寮犱笂闄?2MB銆?600 涓囧儚绱犮€傞殢椤甸潰涓€娆″彇鏈€澶?4 寮?|
| 缁樺埗 | 鎸夎鐩村啓 canvas 瀛楄妭锛屼笉閫忔槑鍍忕礌鐩存帴鎷枫€侀€忔槑鎵嶆贩鍚?|
| 瑙嗛 | 璇嗗埆 `<video>`/`<audio>`/`<source>`锛屾樉绀烘垚鍗＄墖骞跺０鏄庢湰娴忚鍣ㄤ笉鑳芥挱鏀?|
| 閾炬帴 | 鐩搁偦閾炬帴涔嬮棿琛ョ┖鏍硷紙B绔欐槸 `</a><a>` 杩炵潃鍐欙級锛涜繛缁?3 涓互涓娿€屽崟閾炬帴鐭潡銆嶅悎骞舵垚涓€琛?|
| 闇€瑕?JS 鐨勯〉闈?| `script 鈮?5 涓旀鏂囧潡 鈮?2` 鏃舵樉绀烘槑纭彁绀猴紝鑰屼笉鏄櫧灞?|

**鎬ц兘**锛堣繖鏄?娴忚鍣ㄥ法鍗?鐨勬潵婧愶紝宸蹭慨锛夛細

- 鍥剧墖鍘熸湰閫愬儚绱犺蛋 `blend`锛堜竴寮犵収鐗?54 涓囨鍑芥暟璋冪敤 + 杈圭晫妫€鏌ワ級鈫?鏀规寜琛岀洿鍐?- 闀块〉鐢诲竷 3 灞忥紙55MB锛夆啋 2 灞忥紙37MB锛?- 涓€椤靛彇鍥?8 寮?鈫?4 寮狅紝鍗曞浘鏈€楂?420dp 鈫?320dp

**缁撹锛堥噸瑕侊紝鍐欑粰鍚庨潰鐨勪汉锛?*锛氳璁╀簯路鍘熺杩欑被绔欑偣鑳借窇锛岄渶瑕?**JS 寮曟搸 + DOM + CSSOM +
WebRTC/HLS + 闊抽 + 杈撳叆杞彂**锛岄偅鏄暣涓祻瑙堝櫒鐨勯噺绾с€傚疄娴?`ys.mihoyo.com/cloud/` 鍙湁
5833 瀛楄妭銆?5 涓?`<script>`锛屽幓鎺夋爣绛惧悗鍙鏂囧瓧鍙湁銆屼簯路鍘熺銆嶅洓涓瓧鈥斺€旂函 JS 搴旂敤銆?**宸茬‘璁や笉鍙**锛屾祻瑙堝櫒鍥犳鏆傛椂涓嬬嚎锛堣涓嬶級銆?
---

## 2026-11-22 鈥斺€?渚ф粦杩斿洖銆佺數姹犮€佷笂娓稿榻?
**渚ф粦杩斿洖娌℃湁鎻愮ず绠ご**锛氭牴鍥犳槸鏈湴鎻愪氦 `f8a4d7c`锛堝仛銆岄〉闈㈣窡鎵嬮瑙堛€嶆椂锛夊湪缁樺埗澶勫姞浜?`if self.preview.is_none()`锛屾妸鏁翠釜杩斿洖鎻愮ず鎸℃帀浜嗭紱**涓婃父浠庢潵娌℃湁杩欒**銆傚凡閫愯鎭㈠涓婃父鍐欐硶
锛堟尝娴?+ `<`锛屾棤璁烘湁娌℃湁棰勮閮界敾锛夈€?
**鍏呯數鏃朵笉鏄剧ず闂數**锛歚Battery::charging()` 鍙湅鐢甸噺璁℃姤鐨?`status`锛屾病鐪嬪厖鐢靛櫒鏄惁鍦ㄧ嚎
锛坄plugged` 瀛楁涓€鐩磋浜嗕絾娌＄敤锛夈€傚湪 recovery 閲屾墜鏈哄父鎻掔潃鐢佃€岀數閲忚浠嶆姤 `Discharging`锛?鍥犱负骞虫椂鍚姩鍏呯數鐨勬槸 Android 妗嗘灦銆傚凡鏀逛负 `self.plugged || matches!(charge, Charging | Full)`銆?
**椤烘墜淇殑鍋ュ．鎬?*锛氱數閲忚鎶ュ嚭涓嶈璇嗙殑璇嶏紙濡?`Charging fast`锛夋椂锛屽師鏉ヤ細璁╂暣涓數姹犺鏁?澶辫触锛堢數閲忎篃涓簡锛夛紝鐜板湪璁颁负 `Unknown` 浣嗕繚鐣欑數閲忋€?
---

## 2026-11-21 鈥斺€?瑙嗛瑙ｇ爜鍣細鍙互鍔犺浇鍑烘潵

鍦ㄧ湡鏈轰笂楠岃瘉锛?
```bash
insmod /vendor/lib/modules/msm_video.ko     # 鎴愬姛
```

缁撴灉锛歚/dev/video32`锛堣В鐮佸櫒锛夈€乣/dev/video33`锛堢紪鐮佸櫒锛夊嚭鐜帮紝
鍥轰欢 `vpu35_4v.mbn` 浠?`/odm/firmware/` 鍔犺浇鎴愬姛锛?0ms锛夈€?
```
msm_vidc_v4l2 aa00000.qcom,vidc: bound ... (ops msm_vidc_component_ops [msm_video])
```

**缁撹**锛氳繖鍙版墜鏈虹殑瑙嗛纭欢瑙ｇ爜鍣ㄥ湪 recovery 閲岃兘鐢紝鍙槸妯″潡榛樿娌″姞杞姐€?鐩撮摼瑙嗛鎾斁锛堜笉鍚?DRM銆佷笉鍚?JS 鍙栨祦锛夋妧鏈笂鍙锛屽皻鏈疄鐜般€?
---

## 鏇存棭锛氭牳蹇冮€傞厤锛堝凡瀹屾垚骞堕獙璇侊級

- **`/data` 瑙ｅ瘑**锛歮etadata 鍔犲瘑 + `wrappedkey_v0`锛宬eymint/gatekeeper/weaver/eSE 鍏ㄩ摼璺紱
  瀹炴祴 `/data/data` 607 涓洰褰曘€乣/sdcard` 鍙
- **`-62 KEY_REQUIRES_UPGRADE`**锛氬繀椤昏皟 `upgradeKey`锛堢敤缁湡鍚庣殑 blob锛夛紝鍙噸鍚湇鍔℃棤鏁?- **鍘嬬缉蹇収锛圴ABC锛?*锛氭妸鎵嬫満鑷繁鐨?`snapuserd` 鎵撹繘 ramdisk锛涘唴鏍?target 鍚嶆槸 `user`
  涓嶆槸 `dm-user`锛涜〃鍙傛暟蹇呴』 3 娈?`0 0 <鍚嶅瓧>`锛沗init` 瑕?5 娈?- **灞忓箷/瑙︽懜**锛?440脳3200@120銆佸弻鍑诲敜閱?- **OTA 璀﹀憡**锛氬湪 recovery 閲岃瀹樻柟瀹屾暣鍖呭ぇ姒傜巼鍗＄背锛堣嚜 OS4 璧?bootloader 鏈夎嚜宸辩殑绛惧悕鏍￠獙锛?  `disable-verification` 缁曚笉杩囷級銆傚畨瑁呴〉涓庣郴缁熸洿鏂伴〉閮芥湁绾㈠瓧

---

## 寰呭姙

- [ ] **瀹夎/鏇存柊鏃ュ織**锛氬儚 TWRP 涓€鏍峰疄鏃舵粴鍔ㄣ€佽兘婊戝埌搴曢儴鏌ョ湅锛堢敤鎴锋爣涓烘渶楂樹紭鍏堬級
- [ ] **鑴氭湰閲岀殑闊抽噺閿?*锛氶儴鍒嗗畼鏀瑰寘鐨?`update-binary` 鐢?      `getevent -qlc 1 | grep VOLUME` 璇婚煶閲忛敭銆係kyward 娌℃湁 `EVIOCGRAB`锛岀悊璁轰笂涓嶅啿绐侊紝
      浣嗚纭 ramdisk 閲屾湁 `getevent`锛屼笖鑴氭湰杩愯鏈熼棿 UI 涓嶅悶鎺夋寜閿?- [ ] 鍏ㄩ儴鍙傛暟涓庝俊鎭〉搴曢儴鏈夐粦鍧?- [ ] 娴忚鍣細鏆傛椂涓嬬嚎锛屽悗缁啀閫傞厤
- [ ] 鐩撮摼瑙嗛鎾斁锛圴4L2 纭欢瑙ｇ爜锛?- [ ] 浜懧峰師绁炶繖绫?SPA锛氫笉鍙锛岄櫎闈炲疄鐜板畬鏁?JS+DOM

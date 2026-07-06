项目目标
开发一个 Windows 桌面软件。
项目定位：
一个纯娱乐性质的 Windows C 盘"喜报生成器"。
用户运行以后：

不扫描磁盘
不索引磁盘
不修改任何文件
不删除任何文件
不上传任何数据
不联网（除了首次下载资源）

而是：

要求用户提前运行 Everything，然后调用 Everything SDK / IPC 获取索引信息。

整个软件只有一个目的：

把用户电脑目前安装的软件和开发环境，用一种极度浮夸、极度欢乐的方式展示出来。

本项目 MVP 只报喜，不报忧。

绝对不要出现：

建议删除
清理磁盘
卸载软件

不要出现任何可能让用户紧张的提示。

整个软件应该像一场年终颁奖晚会。

技术栈

使用：

Tauri 2
Rust
Vue3
TypeScript

Rust：

负责调用 Everything SDK。

Vue：

负责全部 UI。

扫描方式

不要自己扫描磁盘。

要求：

启动软件后：

如果检测不到 Everything：

弹出：

检测到您尚未启动 Everything。

为了避免像传统扫描工具一样疯狂读取磁盘，

本程序需要借助 Everything 的实时索引。

请启动 Everything 后重新点击继续。

按钮：

重新检测
扫描内容（MVP）

只统计：

通讯软件

例如：

微信

QQ

TIM

企业微信

钉钉

飞书

Telegram

Discord

Steam Chat

浏览器

Chrome

Edge

Firefox

Brave

Opera

Arc

等等

Electron 家族

VSCode

Cursor

Discord

Obsidian

Postman

Typora

Notion

微信开发者工具

企业微信

飞书

等等

开发环境

Node

npm

pnpm

Yarn

Rust

Cargo

Go

Python

Conda

Miniforge

Docker

WSL

Visual Studio

JetBrains

Android Studio

Git

LLVM

Java

Maven

Gradle

游戏平台

Steam

Epic

Battle.net

WeGame

Ubisoft

EA

Minecraft Launcher

常见缓存

Cargo Registry

npm cache

pnpm store

pip cache

Conda pkgs

Docker Image

巨型目录

统计：

Top20

最大的目录

只展示。

UI

整个 UI 风格：

中国小学

中学

大学

最经典：

喜报

风格。

背景：

搜索可商用或公共版权的：

喜报 红色背景

Chinese celebration background

Chinese congratulation background

建议选择：

金色

红色

烟花

祥云

灯笼

横幅

不要 AI 风。

尽量像真正学校贴出来的喜报。

背景素材应来自公共版权或可商用资源。

背景音乐

搜索：

Chinese celebration music

Funny chinese instrumental

Royalty Free Chinese Background

或者 YouTube 的免版权中国风背景音乐。

要求：

喜庆

搞笑

一响起就知道：

"坏了"

踩坑了。

循环播放。

动画

开始扫描：

屏幕中央：

🎆🎆🎆

正在统计您的 Windows 荣誉...


随后：

不断放烟花。

礼炮。

彩带。

金币。

红包。

最后：

背景开始闪。

播放：

锣鼓。

烟花。

礼炮。

整个屏幕进入：

年度颁奖典礼模式。

首页文案

大标题：

🎉🎉🎉

喜 报


副标题：

经过 Windows 荣誉委员会严格审核，

您成功获得：

《2026 Windows 杰出贡献奖》

主统计

例如：

Electron：

12 位

浏览器：

7 位

国产通讯软件：

6 位

开发环境：

31 套

Node：

8 个版本

Python：

14 个环境


全部使用：

超大数字。

调侃文案

例如：

Electron：

Chrome 在您的电脑已经完成殖民。

Cargo：

恭喜获得：

《编译器战略合作伙伴》

Docker：

您的电脑里

可能已经养了几台 Ubuntu。

微信：

聊天记录已达到考古价值。

VSCode：

浏览器，

也是 IDE。

Node：

恭喜您成为：

node_modules 一级供应商。


所有文案保持：

轻松

幽默

没有攻击性。

最终大奖

随机生成：

例如：

🏆

Windows 模范居民

🏆

Chrome 合作伙伴

🏆

Electron 战略投资人

🏆

Node.js 荣誉董事

🏆

Cargo 优秀仓库管理员

🏆

Docker 优秀宿主机

🏆

国产软件杰出贡献奖

MVP 原则

绝对不要：

删除
修改
清理
自动优化
注册表
权限申请
后台驻留
联网上传

软件定位：

100% 娱乐。

用户关闭软件以后：

什么都不会发生。

我还建议加一个隐藏彩蛋：如果检测到用户安装了特别多的开发环境（比如 Node、Rust、Python、Go、Java、Docker、WSL、Visual Studio、JetBrains 全齐），最后播放一段“颁奖词”：
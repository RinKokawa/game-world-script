# GWS · Game World Script

一门面向世界编程的游戏脚本语言。开发者定义世界，世界自行演化。

## 第一个实验

两名剑士分别在 1000 ms 和 1003 ms 出手，挥剑耗时均为 300 ms。如果第一次命中会打断对手，只有第一剑生效。把两人出手时间改成相同，两剑应同时生效。交换容器的遍历顺序也不能改变结果。

首版 Rust 原型演示这个调度问题。编译器目前只实现词法分析，尚不能执行完整的 GWS 脚本。

## 本地运行

安装稳定版 Rust 和 Cargo，在仓库根目录运行以下命令。

```sh
cargo test --workspace --all-targets
cargo run -p gws-runtime --example duel
cargo run -p gws-compiler -- examples/duel.gws
```

最后一条命令输出词元。示例中的命中和中断规则由游戏定义。

## 设计与开发

- [语言设计记录](docs/design.md)
- [开发路线与验收条件](docs/roadmap.md)
- [决斗语法草案](examples/duel.gws)
- [射箭方法草案](examples/archery.gws)

项目处于语言设计阶段，关键字、文件格式及 Rust API 均可能变化。

## 安装 Gitu

[English](installing.md) | 简体中文

### 使用 Cargo
运行下面的命令（推荐）：
```
cargo install gitu --locked
```

……或者从 git 安装，运行：
```
cargo install --git https://github.com/altsem/gitu.git --locked
```

### Arch Linux
你可以从[官方 extra 仓库](https://archlinux.org/packages/extra/x86_64/gitu/)安装 `gitu` 软件包：

```
pacman -S gitu
```

### 使用 Release 二进制文件
gitu 在 GitHub Releases 上提供发布版本，建议从那里安装。

最新版本见[这里](https://github.com/altsem/gitu/releases)。

下载适合你平台的压缩包，把其中的可执行文件解压到 `$PATH` 中的某个目录。常见的有效位置是 `/usr/local/bin`。

### 使用 Mise
你可以使用 [mise-en-place](https://github.com/jdx/mise)（一个多语言版本管理工具），用类似下面的命令安装 gitu 的最新版本，并使其在所有项目中可用：

```shell
mise use -g gitu@latest
```

### 使用 Nix flakes
在支持 flake 的 Nix 平台上从 `master` 构建，请把这个仓库加入你的 inputs：

```nix
inputs = {
  nixpkgs.url = "nixpkgs/nixos-unstable";
  gitu.url = "github:altsem/gitu";
};
```

然后放在你安装软件包的地方（例如 `home-manager`）：

```nix
{ inputs, pkgs, ... }: {
  home.packages = [ inputs.gitu.packages.${pkgs.system}.default ];
}
```

你也可以使用本仓库的二进制缓存，避免自己编译 gitu：

```nix
nix.settings = {
  extra-substituters = [ "https://gitu.cachix.org" ];
  extra-trusted-public-keys =
    [ "gitu.cachix.org-1:iUIaNys1l3W1LF/M8OXzaTl7N/OinGOlzdUJUSc+5eY=" ];
}
```

## Shell 补全
Gitu 可以通过 `completion` 子命令把某个 shell 的补全脚本打印到标准输出。支持的 shell 有 `bash`、`elvish`、`fish`、`powershell` 和 `zsh`。

Bash：
```shell
gitu completion bash > ~/.local/share/bash-completion/completions/gitu
```

Zsh（目标目录必须在你的 `$fpath` 中）：
```shell
gitu completion zsh > ~/.zfunc/_gitu
```

Fish：
```shell
gitu completion fish > ~/.config/fish/completions/gitu.fish
```

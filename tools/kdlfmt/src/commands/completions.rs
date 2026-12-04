use clap::CommandFactory;
use clap_complete::generate;

use crate::cli::{Cli, Shell, ShellCompletionCommandArguments};

pub fn run(args: &ShellCompletionCommandArguments, buffer: &mut impl std::io::Write) {
    let mut cmd = Cli::command();

    let cmd_name = cmd.get_name().to_string();

    let shell = match args.shell {
        Shell::Bash => clap_complete::Shell::Bash,
        Shell::Elvish => clap_complete::Shell::Elvish,
        Shell::Fish => clap_complete::Shell::Fish,
        Shell::Powershell => clap_complete::Shell::PowerShell,
        Shell::Zsh => clap_complete::Shell::Zsh,
        // Nushell has its own generator type, so it needs a bit of special handling.
        Shell::Nushell => {
            return generate(clap_complete_nushell::Nushell, &mut cmd, cmd_name, buffer);
        }
    };

    generate(shell, &mut cmd, cmd_name, buffer);
}

#[cfg(test)]
mod test_run {
    use crate::cli::{Shell, ShellCompletionCommandArguments};

    #[test]
    fn it_should_write_shell_completions() {
        let shells = [
            Shell::Bash,
            Shell::Elvish,
            Shell::Fish,
            Shell::Nushell,
            Shell::Powershell,
            Shell::Zsh,
        ];

        for shell in shells {
            let args = ShellCompletionCommandArguments { shell };

            let mut buffer = Vec::new();

            super::run(&args, &mut buffer);

            assert!(!buffer.is_empty());
        }
    }
}

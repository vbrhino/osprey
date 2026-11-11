//! The Redis read-only gate: a command reaches the server only when it is on the list of reads.

use crate::sql::readonly::Refused;

/// Commands that only read, upper-cased, sorted for `binary_search`.
const ALLOWED: &[&str] = &[
    "BITCOUNT",
    "BITPOS",
    "DBSIZE",
    "DUMP",
    "ECHO",
    "EXISTS",
    "EXPIRETIME",
    "GEODIST",
    "GEOHASH",
    "GEOPOS",
    "GEOSEARCH",
    "GET",
    "GETBIT",
    "GETRANGE",
    "HEXISTS",
    "HGET",
    "HGETALL",
    "HKEYS",
    "HLEN",
    "HMGET",
    "HRANDFIELD",
    "HSCAN",
    "HSTRLEN",
    "HVALS",
    "INFO",
    "LASTSAVE",
    "LCS",
    "LINDEX",
    "LLEN",
    "LPOS",
    "LRANGE",
    "MGET",
    "PEXPIRETIME",
    "PING",
    "PTTL",
    "RANDOMKEY",
    "SCAN",
    "SCARD",
    "SDIFF",
    "SELECT",
    "SINTER",
    "SINTERCARD",
    "SISMEMBER",
    "SMEMBERS",
    "SMISMEMBER",
    "SORT_RO",
    "SRANDMEMBER",
    "SSCAN",
    "STRLEN",
    "SUNION",
    "TIME",
    "TTL",
    "TYPE",
    "XLEN",
    "XPENDING",
    "XRANGE",
    "XREVRANGE",
    "ZCARD",
    "ZCOUNT",
    "ZDIFF",
    "ZINTER",
    "ZLEXCOUNT",
    "ZMSCORE",
    "ZRANDMEMBER",
    "ZRANGE",
    "ZRANGEBYLEX",
    "ZRANGEBYSCORE",
    "ZRANK",
    "ZREVRANGE",
    "ZREVRANGEBYLEX",
    "ZREVRANGEBYSCORE",
    "ZREVRANK",
    "ZSCAN",
    "ZSCORE",
    "ZUNION",
];

/// `(command, subcommand)` pairs that only read, upper-cased, sorted for `binary_search`.
const ALLOWED_SUB: &[(&str, &str)] = &[
    ("CLIENT", "GETNAME"),
    ("CLIENT", "ID"),
    ("CLIENT", "INFO"),
    ("CLIENT", "LIST"),
    ("COMMAND", "COUNT"),
    ("COMMAND", "DOCS"),
    ("COMMAND", "INFO"),
    ("CONFIG", "GET"),
    ("MEMORY", "USAGE"),
    ("OBJECT", "ENCODING"),
    ("OBJECT", "FREQ"),
    ("OBJECT", "IDLETIME"),
    ("OBJECT", "REFCOUNT"),
    ("SLOWLOG", "GET"),
    ("SLOWLOG", "LEN"),
    ("XINFO", "CONSUMERS"),
    ("XINFO", "GROUPS"),
    ("XINFO", "STREAM"),
];

/// Ok when `args` is a command that only reads; Redis has no rollback, so anything else is refused.
pub fn check_read_only(args: &[String]) -> Result<(), Refused> {
    let Some(command) = args.first() else {
        return Err(Refused("empty command".to_owned()));
    };
    let command = command.to_ascii_uppercase();
    if ALLOWED.binary_search(&command.as_str()).is_ok() {
        return Ok(());
    }
    if let Some(sub) = args.get(1)
        && ALLOWED_SUB
            .binary_search(&(command.as_str(), sub.to_ascii_uppercase().as_str()))
            .is_ok()
    {
        return Ok(());
    }
    Err(Refused(format!(
        "{command} can change data or block the server"
    )))
}

#[cfg(test)]
mod tests {
    use super::{ALLOWED, ALLOWED_SUB, check_read_only};

    // The list is the only line of defence: a read dropped from it refuses something the user needs,
    // so every entry is named here rather than read back from the list.
    #[test]
    fn every_allowed_command_passes() {
        for command in [
            "GET",
            "MGET",
            "STRLEN",
            "GETRANGE",
            "EXISTS",
            "TYPE",
            "TTL",
            "PTTL",
            "EXPIRETIME",
            "PEXPIRETIME",
            "DUMP",
            "RANDOMKEY",
            "DBSIZE",
            "SCAN",
            "HGET",
            "HMGET",
            "HGETALL",
            "HKEYS",
            "HVALS",
            "HLEN",
            "HEXISTS",
            "HSTRLEN",
            "HSCAN",
            "HRANDFIELD",
            "LRANGE",
            "LLEN",
            "LINDEX",
            "LPOS",
            "SMEMBERS",
            "SISMEMBER",
            "SMISMEMBER",
            "SCARD",
            "SSCAN",
            "SRANDMEMBER",
            "SINTER",
            "SUNION",
            "SDIFF",
            "SINTERCARD",
            "ZRANGE",
            "ZRANGEBYSCORE",
            "ZREVRANGE",
            "ZREVRANGEBYSCORE",
            "ZRANGEBYLEX",
            "ZREVRANGEBYLEX",
            "ZSCORE",
            "ZMSCORE",
            "ZRANK",
            "ZREVRANK",
            "ZCARD",
            "ZCOUNT",
            "ZLEXCOUNT",
            "ZSCAN",
            "ZRANDMEMBER",
            "ZINTER",
            "ZUNION",
            "ZDIFF",
            "XRANGE",
            "XREVRANGE",
            "XLEN",
            "XPENDING",
            "BITCOUNT",
            "BITPOS",
            "GETBIT",
            "LCS",
            "SORT_RO",
            "GEOPOS",
            "GEODIST",
            "GEOHASH",
            "GEOSEARCH",
            "PING",
            "ECHO",
            "TIME",
            "LASTSAVE",
            "INFO",
            "SELECT",
        ] {
            assert!(
                check_read_only(&[command.to_owned()]).is_ok(),
                "{command} must be allowed"
            );
        }
    }

    // A pair dropped from the subcommand list refuses e.g. `CONFIG GET`, the only way to read config.
    #[test]
    fn every_allowed_subcommand_pair_passes() {
        for (command, sub) in [
            ("OBJECT", "ENCODING"),
            ("OBJECT", "FREQ"),
            ("OBJECT", "IDLETIME"),
            ("OBJECT", "REFCOUNT"),
            ("MEMORY", "USAGE"),
            ("XINFO", "STREAM"),
            ("XINFO", "GROUPS"),
            ("XINFO", "CONSUMERS"),
            ("CLIENT", "INFO"),
            ("CLIENT", "LIST"),
            ("CLIENT", "GETNAME"),
            ("CLIENT", "ID"),
            ("CONFIG", "GET"),
            ("COMMAND", "COUNT"),
            ("COMMAND", "INFO"),
            ("COMMAND", "DOCS"),
            ("SLOWLOG", "GET"),
            ("SLOWLOG", "LEN"),
        ] {
            assert!(
                check_read_only(&[command.to_owned(), sub.to_owned()]).is_ok(),
                "{command} {sub} must be allowed"
            );
        }
    }

    // Redis names are case-insensitive: a case-sensitive list refuses the `get` a user types.
    #[test]
    fn the_verdict_does_not_depend_on_case() {
        for args in [
            vec!["get", "user:1"],
            vec!["hGetAll"],
            vec!["sort_ro", "k"],
            vec!["config", "get"],
            vec!["Object", "encoding"],
            vec!["xinfo", "Groups"],
        ] {
            assert!(check_read_only(&to_args(&args)).is_ok(), "{args:?}");
        }
    }

    // Commands that write, block or run code: one of these on the list changes data with no rollback.
    #[test]
    fn commands_that_write_or_block_are_refused() {
        for command in [
            "SET",
            "DEL",
            "GETDEL",
            "GETEX",
            "SORT",
            "XREADGROUP",
            "BLPOP",
            "BRPOP",
            "BZPOPMIN",
            "EVAL",
            "EVAL_RO",
            "EVALSHA",
            "FCALL",
            "FCALL_RO",
            "PUBLISH",
            "PFCOUNT",
            "KEYS",
            "MULTI",
            "EXEC",
            "WATCH",
            "MONITOR",
            "SUBSCRIBE",
            "FLUSHALL",
            "ZRANGESTORE",
            "GEOSEARCHSTORE",
            "SINTERSTORE",
        ] {
            assert_eq!(
                refusal(&[command]),
                format!("read-only connection: {command} can change data or block the server")
            );
        }
    }

    // A subcommand of an allowed parent is only allowed as a pair: `CONFIG SET` would slip in through
    // the `CONFIG` prefix otherwise.
    #[test]
    fn subcommands_outside_the_pair_list_are_refused() {
        for args in [
            vec!["CLIENT", "KILL"],
            vec!["CONFIG", "SET"],
            vec!["OBJECT", "HELP"],
            vec!["SLOWLOG", "RESET"],
            vec!["XINFO", "HELP"],
        ] {
            assert_eq!(
                refusal(&args),
                format!(
                    "read-only connection: {} can change data or block the server",
                    args[0].to_ascii_uppercase()
                )
            );
        }
    }

    // The bare parent is not its allowed subcommand: `CONFIG` alone can set, `CLIENT` alone can kill.
    #[test]
    fn a_parent_command_without_its_subcommand_is_refused() {
        for command in [
            "CONFIG", "CLIENT", "OBJECT", "MEMORY", "XINFO", "COMMAND", "SLOWLOG",
        ] {
            assert_eq!(
                refusal(&[command]),
                format!("read-only connection: {command} can change data or block the server")
            );
        }
    }

    // Only the name and its subcommand are judged: `SCAN 0 MATCH …` is the read the key tree sends,
    // and an argument that reads like a command must not decide the verdict.
    #[test]
    fn arguments_after_the_name_do_not_change_the_verdict() {
        assert!(
            check_read_only(&to_args(&["SCAN", "0", "MATCH", "user:*", "COUNT", "1000"])).is_ok()
        );
        assert!(check_read_only(&to_args(&["OBJECT", "ENCODING", "user:1"])).is_ok());
        assert!(check_read_only(&to_args(&["GET", "SET"])).is_ok());
        assert_eq!(
            refusal(&["SET", "GET"]),
            "read-only connection: SET can change data or block the server"
        );
    }

    // There is no command to judge in an empty argument list: indexing it would panic.
    #[test]
    fn an_empty_command_is_refused() {
        assert_eq!(refusal(&[]), "read-only connection: empty command");
    }

    // `binary_search` misses entries of an unsorted list at random, so an entry added out of order
    // silently refuses a read.
    #[test]
    fn both_allow_lists_are_sorted() {
        for pair in ALLOWED.windows(2) {
            assert!(pair[0] < pair[1], "{pair:?} is not sorted");
        }
        for pair in ALLOWED_SUB.windows(2) {
            assert!(pair[0] < pair[1], "{pair:?} is not sorted");
        }
    }

    fn refusal(args: &[&str]) -> String {
        check_read_only(&to_args(args))
            .expect_err("the gate must refuse this command")
            .to_string()
    }

    fn to_args(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| (*arg).to_owned()).collect()
    }
}

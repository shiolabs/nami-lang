use super::*;

const FILE: &str = r#"// Ada's.
from nixpkgs import {
	ripgrep
	wl-clipboard
	nodejs
	git
	htop
	python3
}
from cask import rectangle
from aur import spotify

user ada {
	packages {
		ripgrep // everywhere
		nodejs 22
		git {
			~/.gitconfig {
				user {
					name "Ada"
				}
			}
		}
	}
	environment {
		EDITOR "nvim"
	}

	// The Mac's.
	on macos {
		packages {
			rectangle // windows
			git {
				~/.gitconfig {
					credential {
						helper "osxkeychain"
					}
				}
			}
		}
	}
	on linux {
		packages {
			wl-clipboard
			nodejs
		}
		files {
			~/.config/a.toml {
				x 1
			}
		}
	}
	on linux x86 {
		packages {
			spotify
		}
	}
	on arm {
		environment {
			ARCH "arm"
		}
	}
	// The one on the desk.
	on host laptop {
		packages {
			python3 {
				with {
					numpy
				}
			}
		}
		environment {
			SCALE "2"
			EDITOR "nvim"
		}
		aliases {
			ll "ls -l"
		}
	}
	on host tower {
		packages {
			htop
		}
		environment {
			SCALE "1"
		}
	}
}
"#;

fn all() -> Vec<Facts> {
    let mut out = Vec::new();
    for k in kinds_of_computer() {
        for h in ["", "laptop", "tower"] {
            out.push(Facts { host: Some(h.into()), ..Facts::of(&k).unwrap() });
        }
    }
    out
}

fn on(f: &Facts, src: &str) -> Value {
    f.clone().within(|| from_str(src)).unwrap_or_else(|m| panic!("{f}: {m}\n{src}"))
}

/// What someone would write for that one computer, by hand.
fn by_hand(f: &Facts) -> String {
    let (mac, arm, host) = (f.system == "macos", f.processor == "arm", f.host.clone().unwrap());
    let mut names = vec!["ripgrep", "nodejs", "git"];
    let mut t = String::from("user ada {\n\tpackages {\n\t\tripgrep\n\t\tnodejs 22\n\t\tgit {\n\t\t\t~/.gitconfig {\n\t\t\t\tuser {\n\t\t\t\t\tname \"Ada\"\n\t\t\t\t}\n");
    if mac {
        t += "\t\t\t\tcredential {\n\t\t\t\t\thelper \"osxkeychain\"\n\t\t\t\t}\n";
    }
    t += "\t\t\t}\n\t\t}\n";
    if mac {
        t += "\t\trectangle\n";
    } else {
        t += "\t\twl-clipboard\n";
        names.push("wl-clipboard");
    }
    if !mac && !arm {
        t += "\t\tspotify\n";
    }
    if host == "laptop" {
        t += "\t\tpython3 {\n\t\t\twith {\n\t\t\t\tnumpy\n\t\t\t}\n\t\t}\n";
        names.push("python3");
    }
    if host == "tower" {
        t += "\t\thtop\n";
        names.push("htop");
    }
    t += "\t}\n\tenvironment {\n\t\tEDITOR \"nvim\"\n";
    if arm {
        t += "\t\tARCH \"arm\"\n";
    }
    match host.as_str() {
        "laptop" => t += "\t\tSCALE \"2\"\n",
        "tower" => t += "\t\tSCALE \"1\"\n",
        _ => {}
    }
    t += "\t}\n";
    if !mac {
        t += "\tfiles {\n\t\t~/.config/a.toml {\n\t\t\tx 1\n\t\t}\n\t}\n";
    }
    if host == "laptop" {
        t += "\taliases {\n\t\tll \"ls -l\"\n\t}\n";
    }
    t += "}\n";
    let mut top = format!("from nixpkgs import {{\n\t{}\n}}\n", names.join("\n\t"));
    if mac {
        top += "from cask import rectangle\n";
    } else if !arm {
        top += "from aur import spotify\n";
    }
    top + "\n" + &t
}

#[test]
fn each_computer_has_what_would_be_written_for_it_alone() {
    for f in all() {
        assert_eq!(on(&f, FILE), on(&f, &by_hand(&f)), "{f}");
        // The file with the others' blocks blank is the same, and each line where it was.
        let seen = f.clone().within(|| seen_here(FILE));
        assert_eq!(seen.len(), FILE.len());
        assert_eq!(on(&f, &seen), on(&f, FILE), "{f}\n{seen}");
        for (path, line, _) in f.clone().within(|| places(FILE)).unwrap() {
            let name = path.last().unwrap().trim_start_matches("- ").to_string();
            assert!(FILE.lines().nth(line - 1).unwrap().contains(own_name("github", name.split(':').next_back().unwrap()).trim_start_matches("~/")) || ["env", "without"].contains(&name.as_str()), "{path:?} at {line}");
        }
    }
}

/// Three facts, three keys in each of four conditions: every file of them, on every computer.
#[test]
fn every_combination_is_the_sum_of_its_blocks() {
    let conditions = ["", "macos", "linux arm", "x86", "host laptop"];
    let holds = |c: &str, f: &Facts| match c {
        "" => true,
        "macos" => f.system == "macos",
        "linux arm" => f.system == "linux" && f.processor == "arm",
        "x86" => f.processor == "x86",
        _ => f.host.as_deref() == Some("laptop"),
    };
    // Which block has which of two variables, one with a value of the block's own.
    for bits in 0u32..1 << conditions.len() {
        for shared in 0u32..1 << conditions.len() {
            let mut text = String::from("user ada {\n");
            for (i, c) in conditions.iter().enumerate() {
                let mut its = String::new();
                if bits >> i & 1 == 1 {
                    its += &format!("\t\t\tV{i} \"{i}\"\n");
                }
                if shared >> i & 1 == 1 {
                    its += "\t\t\tSAME \"x\"\n";
                }
                if its.is_empty() {
                    continue;
                }
                let block = format!("\tenvironment {{\n{its}\t}}\n");
                text += &if c.is_empty() { block } else { format!("\ton {c} {{\n{block}\t}}\n") };
            }
            text += "}\n";
            for f in all() {
                let mut want = Mapping::new();
                for (i, _) in conditions.iter().enumerate().filter(|(_, c)| holds(c, &f)) {
                    if bits >> i & 1 == 1 {
                        want.insert(format!("V{i}").into(), i.to_string().into());
                    }
                    if shared >> i & 1 == 1 {
                        want.insert("SAME".into(), "x".into());
                    }
                }
                let got = on(&f, &text).get("env").cloned().unwrap_or(Value::Mapping(Mapping::new()));
                assert_eq!(got, Value::Mapping(want), "{f}\n{text}");
            }
        }
    }
}

fn wrong(src: &str) -> (usize, String, String) {
    // (The same on every computer.)
    let said: Vec<Mistake> = all().into_iter().map(|f| f.within(|| from_str(src)).expect_err(src)).collect();
    let bare = |m: &str| kinds_of_computer().iter().fold(m.to_string(), |m, k| m.replace(&k.replace('-', " "), "K"));
    assert!(said.iter().all(|m| m.line == said[0].line && bare(&m.message) == bare(&said[0].message)), "{said:?}");
    (said[0].line, said[0].message.clone(), said[0].hint.clone().unwrap_or_default())
}

#[test]
fn a_condition_is_one_of_a_few() {
    let one = |c: &str| wrong(&format!("user ada {{\n\ton {c} {{\n\t}}\n}}\n"));
    for (c, says) in [("mac", "mac isn't a condition of on"), ("laptop", "laptop isn't a condition of on"), ("linux aarch64", "aarch64 isn't a condition of on"), ("arm linux", "on arm linux: the system goes first"), ("host", "on host needs the computer's name"), ("host a b", "on host takes one name"), ("macos linux", "linux isn't a condition of on"), ("linux host laptop", "host isn't a condition of on")] {
        let (line, m, hint) = one(c);
        assert_eq!((line, m.as_str()), (2, says));
        assert!(!hint.is_empty());
    }
    assert!(one("mac").2.starts_with("Write macos.") && one("laptop").2.contains("on host laptop"));
    assert_eq!(wrong("user ada {\n\ton {\n\t}\n}\n").1, "on needs a condition");
    assert_eq!(wrong("user ada {\n\ton macos\n}\n").1, "on macos needs a { on its line");
    assert_eq!(wrong("user ada {\n\ton macos {\n\t\ton arm {\n\t\t}\n\t}\n}\n").0, 3);
    assert_eq!(wrong("user ada {\n\ton arm {\n\t}\n\ton arm {\n\t}\n}\n").1, "on arm is given twice, first on line 2");
    assert_eq!(wrong("agents {\n\ton macos {\n\t}\n}\n").1, "agents has no on blocks");
    assert!(super::super::from_str("from nixpkgs import jq\n\nsetup work {\n\ton macos {\n\t\tpackages {\n\t\t\tjq\n\t\t}\n\t}\n}\n").is_ok(), "a shared set has them");
    // Further in it's a setting, as before.
    let v = on(&all()[0], "user ada {\n\tnamios {\n\t\tdock {\n\t\t\ton true\n\t\t}\n\t}\n}\n");
    assert_eq!(v["namios"]["dock"]["on"], Value::Bool(true));
    assert!(on(&all()[0], "user ada {\n\ton host \"my computer\" {\n\t}\n}\n").as_mapping().unwrap().is_empty());
}

#[test]
fn what_is_wrong_in_one_is_said_on_every_computer() {
    let file = |body: &str| format!("from nixpkgs import git\nfrom flathub import org.gimp.GIMP as gimp\nfrom aur import yay\nfrom cask import zed\n\nuser ada {{\n\tpackages {{\n\t\tgit\n\t}}\n{body}}}\n");
    let block = |c: &str, p: &str| format!("\ton {c} {{\n\t\tpackages {{\n\t\t\t{p}\n\t\t}}\n\t}}\n");
    let ok = block("linux", "gimp") + &block("linux x86", "yay") + &block("macos", "zed");
    on(&all()[0], &file(&ok));
    // Homebrew has casks for Linux too.
    on(&all()[0], &file(&(block("linux", "gimp") + &block("linux x86", "yay") + &block("linux arm", "zed"))));
    assert_eq!(wrong(&file(&ok.replace("on macos", "on macos arm").replace("zed", "gimp"))).1, "zed is imported and never used");
    let (line, m, _) = wrong(&file(&(ok.clone() + &block("macos x86", "gimp"))));
    assert_eq!((line, m.as_str()), (27, "flathub:org.gimp.GIMP can't be in on macos x86: Flathub's apps are for Linux"));
    assert_eq!(wrong(&file(&(ok.clone() + &block("arm", "yay")))).1, "aur:yay can't be in on arm: the AUR's packages are for x86 Linux");
    assert_eq!(wrong(&file(&(ok.clone() + &block("host x", "nope")))).1, "nope: where is it from?");
    assert_eq!(wrong(&file(&(ok.clone() + "\ton host x {\n\t\tenvironment {\n\t\t\tA 1\n\t\t}\n\t}\n"))).1, "A needs text");
    // A key given twice in the one block, and an unused import.
    assert_eq!(wrong(&file(&(ok + "\ton host x {\n\t\thistory 3\n\t\thistory 4\n\t}\n"))).1, "history is given twice, first on line 26");
}

#[test]
fn blocks_only_add() {
    let two = |a: &str, x: &str, b: &str, y: &str| format!("from nixpkgs import {{\n\tnodejs\n}}\n\nuser ada {{\n{}{}}}\n", if a.is_empty() { format!("{x}\n") } else { format!("on {a} {{\n{x}\n}}\n") }, format!("on {b} {{\n{y}\n}}\n"));
    let (v, w) = ("packages {\nnodejs 22\n}", "packages {\nnodejs 20\n}");
    let (line, m, _) = wrong(&two("", v, "macos", w));
    assert_eq!((line, m.as_str()), (11, "nodejs has two values on macos x86: line 7 and line 11"));
    // Both can hold at once: a system and a processor, a system and a name.
    for (a, b, on) in [("macos", "arm", "macos arm"), ("linux", "host laptop", "linux x86, host laptop"), ("linux x86", "x86", "linux x86")] {
        assert_eq!(wrong(&two(a, v, b, w)).1, format!("nodejs has two values on {on}: line 8 and line 13"), "{a}, {b}");
    }
    // These never can.
    for (a, b) in [("macos", "linux"), ("linux arm", "x86"), ("host a", "host b"), ("macos arm", "macos x86")] {
        on(&all()[0], &two(a, v, b, w));
    }
    // The same value is no two, and a name alone takes the version and the settings of another.
    let f = &all()[0];
    let get = |x: &str, y: &str| serde_yaml::to_string(&on(f, &two("", x, "linux", y))["packages"]).unwrap();
    assert_eq!(get(v, v), "- nodejs: '22'\n");
    assert_eq!(get("packages {\nnodejs\n}", v), "- nodejs: '22'\n");
    assert_eq!(get(v, "packages {\nnodejs\n}"), "- nodejs: '22'\n");
    assert_eq!(get(v, "packages {\nnodejs {\nservice true\n}\n}"), "- nodejs:\n    version: '22'\n    service: true\n");
    let env = |x: &str, y: &str| format!("user ada {{\nenvironment {{\nA {x}\n}}\non linux {{\nenvironment {{\nA {y}\n}}\n}}\n}}\n");
    assert_eq!(wrong(&env("\"1\"", "\"2\"")).1, "A has two values on linux x86: line 3 and line 7");
    // A list has an order, so two are never one.
    assert!(wrong("user ada {\nfiles {\n~/.a.json {\nx [1 2]\n}\n}\non arm {\nfiles {\n~/.a.json {\nx [1 3]\n}\n}\n}\n}\n").1.starts_with("x has two values on linux arm"));
    assert!(wrong("user ada {\nhistory 3\non arm {\nhistory 4\n}\n}\n").1.starts_with("history has two values"));
}

#[test]
fn in_a_system_a_project_and_a_package() {
    let mac = Facts { host: Some("x".into()), ..Facts::of("macos-arm").unwrap() };
    let linux = Facts { host: Some("x".into()), ..Facts::of("linux-x86").unwrap() };
    let p = "from nixpkgs import {\n\tnodejs\n\tpostgresql\n}\n\nproject shop {\n\tpackages {\n\t\tnodejs\n\t}\n\ton linux {\n\t\tpackages {\n\t\t\tpostgresql\n\t\t}\n\t\tservices {\n\t\t\tdb {\n\t\t\t\trun \"postgres\"\n\t\t\t}\n\t\t}\n\t\ttasks {\n\t\t\ttest \"make test\"\n\t\t}\n\t}\n}\n";
    assert_eq!(on(&mac, p).as_mapping().unwrap().len(), 1);
    assert_eq!(on(&linux, p)["services"][0]["db"]["run"], Value::from("postgres"));
    let p = "package tool {\n\tversion 1\n\ton macos {\n\t\tsource https://x/mac.tgz\n\t\ttest `tool` \"mac\"\n\t}\n\ton linux {\n\t\tsource https://x/linux.tgz\n\t\tprovides desktop {\n\t\t\tsession tool\n\t\t}\n\t}\n\ttest `tool -v` \"1\"\n}\n";
    assert_eq!((on(&mac, p)["source"]["url"].as_str(), on(&linux, p)["source"]["url"].as_str()), (Some("https://x/mac.tgz"), Some("https://x/linux.tgz")));
    assert_eq!((on(&mac, p)["test"].as_mapping().unwrap().len(), on(&linux, p)["test"].as_mapping().unwrap().len()), (2, 1));
    assert_eq!(on(&mac, p)["name"].as_str(), Some("tool"));
    // A computer's own file says its name.
    let s = "system laptop {\n\ton host laptop {\n\t\ttimezone UTC\n\t}\n}\n";
    let here = |s: &str| Facts::of("linux-x86").unwrap().within(|| from_str(s)).unwrap();
    assert_eq!(here(s)["timezone"].as_str(), Some("UTC"));
    assert!(here(&s.replace("system laptop", "system tower")).get("timezone").is_none());
}

#[test]
fn an_edit_leaves_the_blocks_it_isnt_about() {
    crate::tests::an_index();
    let change = |f: &Facts, text: &str, edit: &dyn Fn(&mut Value)| {
        let mut v = on(f, text);
        edit(&mut v);
        let out = f.clone().within(|| put(text, &v)).unwrap_or_else(|m| panic!("{f}: {m}"));
        assert!(same_sets(&on(f, &out), &v), "{f}\n{out}");
        out
    };
    let list = |v: &mut Value, go: &dyn Fn(&mut Vec<Value>)| go(v["packages"].as_sequence_mut().unwrap());
    for f in all() {
        assert_eq!(change(&f, FILE, &|_| {}), FILE, "nothing changed");
        // Something new goes in the block's own lines, for every computer.
        let out = change(&f, FILE, &|v| list(v, &|l| l.push("jq".into())));
        assert_eq!(out, FILE.replace("\tpython3\n}", "\tpython3\n\tjq\n}").replacen("\t\t}\n\t}\n\tenvironment", "\t\t}\n\t\tjq\n\t}\n\tenvironment", 1), "{f}");
        let out = change(&f, FILE, &|v| { v.as_mapping_mut().unwrap().insert("history".into(), 5.into()); });
        assert_eq!(out, FILE.replace("\n\n\t// The Mac's.", "\n\thistory 5\n\n\t// The Mac's."), "{f}");
        // Each package here goes, wherever it is; what the others have stays, with its import.
        let n = on(&f, FILE)["packages"].as_sequence().unwrap().len();
        for i in 0..n {
            let before = on(&f, FILE)["packages"][i].clone();
            let out = change(&f, FILE, &|v| list(v, &|l| drop(l.remove(i))));
            for o in all() {
                let (a, b) = (on(&o, FILE), on(&o, &out));
                let gone = a["packages"].as_sequence().unwrap().iter().filter(|p| !b["packages"].as_sequence().unwrap().contains(p)).count();
                assert!(gone <= 1, "{f}, {o}: {before:?}\n{out}");
            }
            assert!(out.contains("// Ada's.") && out.contains("// The Mac's.") && out.contains("// The one on the desk."));
        }
        // A variable of a block that holds is changed there.
        if f.host.as_deref() == Some("laptop") {
            let out = change(&f, FILE, &|v| v["env"]["SCALE"] = "3".into());
            assert_eq!(out, FILE.replace("SCALE \"2\"", "SCALE \"3\""));
            // One both have, in both.
            let out = change(&f, FILE, &|v| v["env"]["EDITOR"] = "hx".into());
            assert_eq!(out, FILE.replace("\"nvim\"", "\"hx\""));
            let out = change(&f, FILE, &|v| list(v, &|l| { let i = l.iter().position(|p| p.get("python3").is_some()).unwrap(); l[i]["python3"]["version"] = "3.12".into(); }));
            assert_eq!(out, FILE.replace("\t\t\t\t\tnumpy\n\t\t\t\t}\n", "\t\t\t\t\tnumpy\n\t\t\t\t}\n\t\t\t\tversion 3.12\n"));
        }
        let out = change(&f, FILE, &|v| list(v, &|l| { let i = l.iter().position(|p| p.get("nodejs").is_some()).unwrap(); l[i]["nodejs"] = "24".into(); }));
        assert_eq!(out, FILE.replace("nodejs 22", "nodejs 24"), "{f}");
    }
}


#[test]
fn the_whole_file_is_read_and_written_with_its_blocks() {
    let v = raw(FILE).unwrap();
    let keys: Vec<&str> = v.as_mapping().unwrap().keys().filter_map(Value::as_str).collect();
    assert_eq!(keys, ["packages", "env", "on macos", "on linux", "on linux x86", "on arm", "on host laptop", "on host tower"]);
    assert!(keys.iter().skip(2).all(|k| is_on(k)) && !is_on("packages") && !is_on("on nothing"));
    assert_eq!(put_raw(FILE, &v).unwrap(), FILE);
    // Written from nothing, it's the same file.
    let new = put_raw("user ada {\n}\n", &v).unwrap();
    assert_eq!(raw(&new).unwrap(), v, "{new}");
    all().iter().for_each(|f| assert_eq!(on(f, &new), on(f, FILE)));
    // A block changed, one gone, one new.
    let mut w = v.clone();
    w["on macos"]["packages"].as_sequence_mut().unwrap().push("cask:zed".into());
    w.as_mapping_mut().unwrap().shift_remove("on host tower");
    w.as_mapping_mut().unwrap().insert("on x86".into(), serde_yaml::from_str("{aliases: {l: ls}}").unwrap());
    let out = put_raw(FILE, &w).unwrap();
    assert_eq!(raw(&out).unwrap(), w, "{out}");
    assert!(out.contains("// windows") && out.contains("\ton x86 {\n\t\taliases {\n\t\t\tl \"ls\"\n") && !out.contains("htop"), "{out}");
    // Each part alone, on its own lines.
    let parts = parts(FILE);
    assert_eq!(parts.len(), 7);
    assert!(parts.iter().all(|p| p.len() == FILE.len() && from_str(p).is_ok()));
    assert_eq!(from_str(&parts[1]).unwrap(), v["on macos"]);
    assert!(Facts::of("linux-x86").unwrap().within(|| places_elsewhere(FILE)).iter().any(|(on, p, l)| on == "on macos" && p == &["packages", "- cask:rectangle"] && *l == 32));
}

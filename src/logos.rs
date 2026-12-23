// ASCII art logos adapted from neofetch (https://github.com/dylanaraps/neofetch)
// and fastfetch (https://github.com/fastfetch-cli/fastfetch), both under the MIT
// License. The `${cN}` markers are color placeholders resolved at render time.

pub struct LogoArt {
    pub art: &'static str,
    pub colors: &'static [u8],
}

pub struct Logo {
    pub name: &'static str,
    pub full: LogoArt,
    pub small: Option<LogoArt>,
}

pub static LOGOS: &[Logo] = &[
    Logo {
        name: "ubuntu",
        full: LogoArt {
            art: r#"${c1}            .-/+oossssoo+/-.
        `:+ssssssssssssssssss+:`
      -+ssssssssssssssssssyyssss+-
    .ossssssssssssssssss${c2}dMMMNy${c1}sssso.
   /sssssssssss${c2}hdmmNNmmyNMMMMh${c1}ssssss/
  +sssssssss${c2}hm${c1}yd${c2}MMMMMMMNddddy${c1}ssssssss+
 /ssssssss${c2}hNMMM${c1}yh${c2}hyyyyhmNMMMNh${c1}ssssssss/
.ssssssss${c2}dMMMNh${c1}ssssssssss${c2}hNMMMd${c1}ssssssss.
+ssss${c2}hhhyNMMNy${c1}ssssssssssss${c2}yNMMMy${c1}sssssss+
oss${c2}yNMMMNyMMh${c1}ssssssssssssss${c2}hmmmh${c1}ssssssso
oss${c2}yNMMMNyMMh${c1}sssssssssssssshmmmh${c1}ssssssso
+ssss${c2}hhhyNMMNy${c1}ssssssssssss${c2}yNMMMy${c1}sssssss+
.ssssssss${c2}dMMMNh${c1}ssssssssss${c2}hNMMMd${c1}ssssssss.
 /ssssssss${c2}hNMMM${c1}yh${c2}hyyyyhdNMMMNh${c1}ssssssss/
  +sssssssss${c2}dm${c1}yd${c2}MMMMMMMMddddy${c1}ssssssss+
   /sssssssssss${c2}hdmNNNNmyNMMMMh${c1}ssssss/
    .ossssssssssssssssss${c2}dMMMNy${c1}sssso.
      -+sssssssssssssssss${c2}yyy${c1}ssss+-
        `:+ssssssssssssssssss+:`
            .-/+oossssoo+/-."#,
            colors: &[1, 7, 3],
        },
        small: Some(LogoArt {
            art: r#"${c1}         _
     ---(_)
 _/  ---  \\
(_) |   |
  \\  --- _/
     ---(_)"#,
            colors: &[1, 7, 3],
        }),
    },
    Logo {
        name: "debian",
        full: LogoArt {
            art: r#"${c2}       _,met$$$$$gg.
    ,g$$$$$$$$$$$$$$$P.
  ,g$$P"     """Y$$.".
 ,$$P'              `$$$.
',$$P       ,ggs.     `$$b:
`d$$'     ,$P"'   ${c1}.${c2}    $$$
 $$P      d$'     ${c1},${c2}    $$P
 $$:      $$.   ${c1}-${c2}    ,d$$'
 $$;      Y$b._   _,d$P'
 Y$$.    ${c1}`.${c2}`"Y$$$$P"'
${c2} `$$b      ${c1}"-.__
${c2}  `Y$$
   `Y$$.
     `$$b.
       `Y$$b.
          `"Y$b._
              `""""#,
            colors: &[1, 7, 3],
        },
        small: Some(LogoArt {
            art: r#"${c1}  _____
 /  __ \\
|  /    |
|  \\___-
-_
  --_"#,
            colors: &[1, 7, 3],
        }),
    },
    Logo {
        name: "arch",
        full: LogoArt {
            art: r#"${c1}                   -`
                  .o+`
                 `ooo/
                `+oooo:
               `+oooooo:
               -+oooooo+:
             `/:-:++oooo+:
            `/++++/+++++++:
           `/++++++++++++++:
          `/+++o${c2}oooooooo${c1}oooo/`
${c2}         ${c1}./${c2}ooosssso++osssssso${c1}+`
${c2}        .oossssso-````/ossssss+`
       -osssssso.      :ssssssso.
      :osssssss/        osssso+++.
     /ossssssss/        +ssssooo/-
   `/ossssso+/:-        -:/+osssso+-
  `+sso+:-`                 `.-/+oso:
 `++:.                           `-/+/
 .`                                 `/"#,
            colors: &[6, 6, 7, 1],
        },
        small: Some(LogoArt {
            art: r#"${c1}      /\\
     /  \\
    /\\   \\
${c2}   /      \\
  /   ,,   \\
 /   |  |  -\\
/_-''    ''-_\\"#,
            colors: &[6, 7, 1],
        }),
    },
    Logo {
        name: "cachyos",
        full: LogoArt {
            art: r#"           ${c3}.${c1}-------------------------:
          .${c2}+=${c1}========================.
         :${c2}++${c1}===${c2}++===${c1}===============-       :${c2}++${c1}-
        :${c2}*++${c1}====${c2}+++++==${c1}===========-        .==:
       -${c2}*+++${c1}=====${c2}+***++=${c1}=========:
      =${c2}*++++=${c1}=======------------:
     =${c2}*+++++=${c1}====-                     ${c3}...${c1}
   .${c2}+*+++++${c1}=-===:                    .${c2}=+++=${c1}:
  :${c2}++++${c1}=====-==:                     -***${c2}**${c1}+
 :${c2}++=${c1}=======-=.                      .=+**+${c3}.${c1}
.${c2}+${c1}==========-.                          ${c3}.${c1}
 :${c2}+++++++${c1}====-                                ${c3}.${c1}--==-${c3}.${c1}
  :${c2}++${c1}==========.                             ${c3}:${c2}+++++++${c1}${c3}:
   ${c1}.-===========.                            =*****+*+
    ${c1}.-===========:                           .+*****+:
      ${c1}-=======${c2}++++${c1}:::::::::::::::::::::::::-:  ${c3}.${c1}---:
       :======${c2}++++${c1}====${c2}+++******************=.
        ${c1}:=====${c2}+++${c1}==========${c2}++++++++++++++*-
         ${c1}.====${c2}++${c1}==============${c2}++++++++++*-
          ${c1}.===${c2}+${c1}==================${c2}+++++++:
           ${c1}.-=======================${c2}+++:
             ${c3}.........................."#,
            colors: &[6, 2, 240],
        },
        small: Some(LogoArt {
            art: r#"     ...........
    ${c2}/,,,,${c1}...../
   ${c2}/,,,${c1}..${c2},,${c1}../   ${c2}()
  ${c2}/,,,,${c1}../
 ${c2}/,,,${c1}.../     ${c1}/'\
${c2}/,${c1}...../      ${c2}\,/
${c2}\,,,,,,\\             ${c1}_
 ${c2}\,,${c1}....\\           ${c1}/ \
  ${c1}\...${c2},${c1}..\\          ${c2}\_/
   ${c1}\..${c2},,,,,,,,,,,,/
    ${c1}\${c2},,${c1}........${c2},,/"#,
            colors: &[6, 2, 240],
        }),
    },
    Logo {
        name: "fedora",
        full: LogoArt {
            art: r#"${c1}          /:-------------:\\
       :-------------------::
     :-----------${c2}/shhOHbmp${c1}---:\\
   /-----------${c2}omMMMNNNMMD  ${c1}---:
  :-----------${c2}sMMMMNMNMP${c1}.    ---:
 :-----------${c2}:MMMdP${c1}-------    ---\\
,------------${c2}:MMMd${c1}--------    ---:
:------------${c2}:MMMd${c1}-------    .---:
:----    ${c2}oNMMMMMMMMMNho${c1}     .----:
:--     .${c2}+shhhMMMmhhy++${c1}   .------/
:-    -------${c2}:MMMd${c1}--------------:
:-   --------${c2}/MMMd${c1}-------------;
:-    ------${c2}/hMMMy${c1}------------:
:--${c2} :dMNdhhdNMMNo${c1}------------;
:---${c2}:sdNMMMMNds:${c1}------------:
:------${c2}:://:${c1}-------------::
:---------------------://"#,
            colors: &[4, 7, 1],
        },
        small: Some(LogoArt {
            art: r#"${c2}      _____
     /   __)${c1}\\${c2}
     |  /  ${c1}\\ \\${c2}
  ${c1}__${c2}_|  |_${c1}_/ /${c2}
 ${c1}/ ${c2}(_    _)${c1}_/${c2}
${c1}/ /${c2}  |  |
${c1}\\ \\${c2}__/  |
 ${c1}\\${c2}(_____/"#,
            colors: &[4, 7, 1],
        }),
    },
    Logo {
        name: "linuxmint",
        full: LogoArt {
            art: r#"${c2}             ...-:::::-...
${c2}          .-MMMMMMMMMMMMMMM-.
      .-MMMM${c1}`..-:::::::-..`${c2}MMMM-.
    .:MMMM${c1}.:MMMMMMMMMMMMMMM:.${c2}MMMM:.
   -MMM${c1}-M---MMMMMMMMMMMMMMMMMMM.${c2}MMM-
 `:MMM${c1}:MM`  :MMMM:....::-...-MMMM:${c2}MMM:`
 :MMM${c1}:MMM`  :MM:`  ``    ``  `:MMM:${c2}MMM:
.MMM${c1}.MMMM`  :MM.  -MM.  .MM-  `MMMM.${c2}MMM.
:MMM${c1}:MMMM`  :MM.  -MM-  .MM:  `MMMM-${c2}MMM:
:MMM${c1}:MMMM`  :MM.  -MM-  .MM:  `MMMM:${c2}MMM:
:MMM${c1}:MMMM`  :MM.  -MM-  .MM:  `MMMM-${c2}MMM:
.MMM${c1}.MMMM`  :MM:--:MM:--:MM:  `MMMM.${c2}MMM.
 :MMM${c1}:MMM-  `-MMMMMMMMMMMM-`  -MMM-${c2}MMM:
  :MMM${c1}:MMM:`                `:MMM:${c2}MMM:
   .MMM${c1}.MMMM:--------------:MMMM.${c2}MMM.
     '-MMMM${c1}.-MMMMMMMMMMMMMMM-.${c2}MMMM-'
       '.-MMMM${c1}``--:::::--``${c2}MMMM-.'
${c2}            '-MMMMMMMMMMMMM-'
${c2}               ``-:::::-``"#,
            colors: &[2, 7],
        },
        small: Some(LogoArt {
            art: r#"${c1} ___________
|_          \\
  | ${c2}| _____ ${c1}|
  | ${c2}| | | | ${c1}|
  | ${c2}| | | | ${c1}|
  | ${c2}\\__${c2}___/ ${c1}|
  \\_________/"#,
            colors: &[2, 7],
        }),
    },
    Logo {
        name: "opensuse",
        full: LogoArt {
            art: r#"${c2}           .;ldkO0000Okdl;.
       .;d00xl:^''''''^:ok00d;.
     .d00l'                'o00d.
   .d0Kd'${c1}  Okxol:;,.          ${c2}:O0d.
  .OK${c1}KKK0kOKKKKKKKKKKOxo:,      ${c2}lKO.
 ,0K${c1}KKKKKKKKKKKKKKK0P^${c2},,,${c1}^dx:${c2}    ;00,
.OK${c1}KKKKKKKKKKKKKKKk'${c2}.oOPPb.${c1}'0k.${c2}   cKO.
:KK${c1}KKKKKKKKKKKKKKK: ${c2}kKx..dd ${c1}lKd${c2}   'OK:
dKK${c1}KKKKKKKKKOx0KKKd ${c2}^0KKKO' ${c1}kKKc${c2}   dKd
dKK${c1}KKKKKKKKKK;.;oOKx,..${c2}^${c1}..;kKKK0.${c2}  dKd
:KK${c1}KKKKKKKKKK0o;...^cdxxOK0O/^^'  ${c2}.0K:
 kKK${c1}KKKKKKKKKKKKK0x;,,......,;od  ${c2}lKk
 '0K${c1}KKKKKKKKKKKKKKKKKKKK00KKOo^  ${c2}c00'
  'kK${c1}KKOxddxkOO00000Okxoc;''   ${c2}.dKk'
    l0Ko.                    .c00l'
     'l0Kk:.              .;xK0l'
        'lkK0xl:;,,,,;:ldO0kl'
            '^:ldxkkkkxdl:^'"#,
            colors: &[2, 7],
        },
        small: Some(LogoArt {
            art: r#"${c1}  _______
__|   __ \\
     / .\\ \\
     \\__/ |
   _______|
   \\_______
__________/"#,
            colors: &[2, 7],
        }),
    },
    Logo {
        name: "alpine",
        full: LogoArt {
            art: r#"${c1}       .hddddddddddddddddddddddh.
      :dddddddddddddddddddddddddd:
     /dddddddddddddddddddddddddddd/
    +dddddddddddddddddddddddddddddd+
  `sdddddddddddddddddddddddddddddddds`
 `ydddddddddddd++hdddddddddddddddddddy`
.hddddddddddd+`  `+ddddh:-sdddddddddddh.
hdddddddddd+`      `+y:    .sddddddddddh
ddddddddh+`   `//`   `.`     -sddddddddd
ddddddh+`   `/hddh/`   `:s-    -sddddddd
ddddh+`   `/+/dddddh/`   `+s-    -sddddd
ddd+`   `/o` :dddddddh/`   `oy-    .yddd
hdddyo+ohddyosdddddddddho+oydddy++ohdddh
.hddddddddddddddddddddddddddddddddddddh.
 `yddddddddddddddddddddddddddddddddddy`
  `sdddddddddddddddddddddddddddddddds`
    +dddddddddddddddddddddddddddddd+
     /dddddddddddddddddddddddddddd/
      :dddddddddddddddddddddddddd:
       .hddddddddddddddddddddddh."#,
            colors: &[4, 5, 7, 6],
        },
        small: Some(LogoArt {
            art: r#"${c1}   /\\ /\\
  /${c2}/ ${c1}\\  \\
 /${c2}/   ${c1}\\  \\
/${c2}//    ${c1}\\  \\
${c2}//      ${c1}\\  \\
         \\"#,
            colors: &[4, 7],
        }),
    },
    Logo {
        name: "kali",
        full: LogoArt {
            art: r#"${c1}..............
            ..,;:ccc,.
          ......''';lxO.
.....''''..........,:ld;
           .';;;:::;,,.x,
      ..'''.            0Xxoc:,.  ...
  ....                ,ONkc;,;cokOdc',.
 .                   OMo           ':${c2}dd${c1}o.
                    dMc               :OO;
                    0M.                 .:o.
                    ;Wd
                     ;XO,
                       ,d0Odlc;,..
                           ..',;:cdOOd::,.
                                    .:d;.':;.
                                       'd,  .'
                                         ;l   ..
                                          .o
                                            c
                                            .'
                                             ."#,
            colors: &[4, 8],
        },
        small: None,
    },
    Logo {
        name: "gentoo",
        full: LogoArt {
            art: r#"${c1}         -/oyddmdhs+:.
     -o${c2}dNMMMMMMMMNNmhy+${c1}-`
   -y${c2}NMMMMMMMMMMMNNNmmdhy${c1}+-
 `o${c2}mMMMMMMMMMMMMNmdmmmmddhhy${c1}/`
 om${c2}MMMMMMMMMMMN${c1}hhyyyo${c2}hmdddhhhd${c1}o`
.y${c2}dMMMMMMMMMMd${c1}hs++so/s${c2}mdddhhhhdm${c1}+`
 oy${c2}hdmNMMMMMMMN${c1}dyooy${c2}dmddddhhhhyhN${c1}d.
  :o${c2}yhhdNNMMMMMMMNNNmmdddhhhhhyym${c1}Mh
    .:${c2}+sydNMMMMMNNNmmmdddhhhhhhmM${c1}my
       /m${c2}MMMMMMNNNmmmdddhhhhhmMNh${c1}s:
    `o${c2}NMMMMMMMNNNmmmddddhhdmMNhs${c1}+`
  `s${c2}NMMMMMMMMNNNmmmdddddmNMmhs${c1}/.
 /N${c2}MMMMMMMMNNNNmmmdddmNMNdso${c1}:`
+M${c2}MMMMMMNNNNNmmmmdmNMNdso${c1}/-
yM${c2}MNNNNNNNmmmmmNNMmhs+/${c1}-`
/h${c2}MMNNNNNNNNMNdhs++/${c1}-`
`/${c2}ohdmmddhys+++/:${c1}.`
  `-//////:--."#,
            colors: &[5, 7],
        },
        small: Some(LogoArt {
            art: r#"${c1} _-----_
(       \\
\    0   \\
${c2} \        )
 /      _/
(     _-
\____-"#,
            colors: &[5, 7],
        }),
    },
    Logo {
        name: "nixos",
        full: LogoArt {
            art: r#"${c1}          ::::.    ${c2}':::::     ::::'
${c1}          ':::::    ${c2}':::::.  ::::'
${c1}            :::::     ${c2}'::::.:::::
${c1}      .......:::::..... ${c2}::::::::
${c1}     ::::::::::::::::::. ${c2}::::::    ${c1}::::.
    ::::::::::::::::::::: ${c2}:::::.  ${c1}.::::'
${c2}           .....           ::::' ${c1}:::::'
${c2}          :::::            '::' ${c1}:::::'
${c2} ........:::::               ' ${c1}:::::::::::.
${c2}:::::::::::::                 ${c1}:::::::::::::
${c2} ::::::::::: ${c1}..              ${c1}:::::
${c2}     .::::: ${c1}.:::            ${c1}:::::
${c2}    .:::::  ${c1}:::::          ${c1}'''''    ${c2}.....
    :::::   ${c1}':::::.  ${c2}......:::::::::::::'
     :::     ${c1}::::::. ${c2}':::::::::::::::::'
${c1}            .:::::::: ${c2}'::::::::::
${c1}           .::::''::::.     ${c2}'::::.
${c1}          .::::'   ::::.     ${c2}'::::.
${c1}         .::::      ::::      ${c2}'::::."#,
            colors: &[4, 6],
        },
        small: Some(LogoArt {
            art: r#"  ${c1}  \\\\  \\\\ //
 ==\\\\__\\\\/ //
   //   \\\\//
==//     //==
 //\\\\___//
// /\\\\  \\\\==
  // \\\\  \\\\"#,
            colors: &[4, 6],
        }),
    },
    Logo {
        name: "void",
        full: LogoArt {
            art: r#"${c1}                __.;=====;.__
            _.=+==++=++=+=+===;.
             -=+++=+===+=+=+++++=_
        .     -=:``     `--==+=++==.
       _vi,    `            --+=++++:
      .uvnvi.       _._       -==+==+.
     .vvnvnI`    .;==|==;.     :|=||=|.
${c2}+QmQQm${c1}pvvnv; ${c2}_yYsyQQWUUQQQm #QmQ#${c1}:${c2}QQQWUV$QQm.
${c2} -QQWQW${c1}pvvo${c2}wZ?.wQQQE${c1}==<${c2}QWWQ/QWQW.QQWW${c1}(: ${c2}jQWQE
${c2}  -$QQQQmmU'  jQQQ@${c1}+=<${c2}QWQQ)mQQQ.mQQQC${c1}+;${c2}jWQQ@'
${c2}   -$WQ8Y${c1}nI:   ${c2}QWQQwgQQWV${c1}`${c2}mWQQ.jQWQQgyyWW@!
${c1}     -1vvnvv.     `~+++`        ++|+++
      +vnvnnv,                 `-|===
       +vnvnvns.           .      :=-
        -Invnvvnsi..___..=sv=.     `
          +Invnvnvnnnnnnnnvvnn;.
            ~|Invnvnvvnvvvnnv}+`
               -~|{*l}*|~"#,
            colors: &[2, 8],
        },
        small: Some(LogoArt {
            art: r#"${c1}    _______
 _ \\______ -
| \\  ___  \\ |
| | /   \ | |
| | \___/ | |
| \\______ \\_|
 -_______\\"#,
            colors: &[2, 8],
        }),
    },
    Logo {
        name: "raspbian",
        full: LogoArt {
            art: r#"${c1}  `.::///+:/-.        --///+//-:``
 `+oooooooooooo:   `+oooooooooooo:
  /oooo++//ooooo:  ooooo+//+ooooo.
  `+ooooooo:-:oo-  +o+::/ooooooo:
   `:oooooooo+``    `.oooooooo+-
     `:++ooo/.        :+ooo+/.`
        ${c2}...`  `.----.` ``..
     .::::-``:::::::::.`-:::-`
    -:::-`   .:::::::-`  `-:::-
   `::.  `.--.`  `` `.---.``.::`
       .::::::::`  -::::::::` `
 .::` .:::::::::- `::::::::::``::.
-:::` ::::::::::.  ::::::::::.`:::-
::::  -::::::::.   `-::::::::  ::::
-::-   .-:::-.``....``.-::-.   -::-
 .. ``       .::::::::.     `..`..
   -:::-`   -::::::::::`  .:::::`
   :::::::` -::::::::::` :::::::.
   .:::::::  -::::::::. ::::::::
    `-:::::`   ..--.`   ::::::.
      `...`  `...--..`  `...`
            .::::::::::
             `.-::::-`"#,
            colors: &[2, 1],
        },
        small: Some(LogoArt {
            art: r#"${c1}   .~~.   .~~.
  '. \\ ' ' / .'
${c2}   .~ .~~~..~.
  : .~.'~'.~. :
 ~ (   ) (   ) ~
( : '~'.~.'~' : )
 ~ .~ (   ) ~. ~
  (  : '~' :  )
   '~ .~~~. ~'
       '~'"#,
            colors: &[2, 1],
        }),
    },
    Logo {
        name: "elementary",
        full: LogoArt {
            art: r#"${c2}         eeeeeeeeeeeeeeeee
      eeeeeeeeeeeeeeeeeeeeeee
    eeeee  eeeeeeeeeeee   eeeee
  eeee   eeeee       eee     eeee
 eeee   eeee          eee     eeee
eee    eee            eee       eee
eee   eee            eee        eee
ee    eee           eeee       eeee
ee    eee         eeeee      eeeeee
ee    eee       eeeee      eeeee ee
eee   eeee   eeeeee      eeeee  eee
eee    eeeeeeeeee     eeeeee    eee
 eeeeeeeeeeeeeeeeeeeeeeee    eeeee
  eeeeeeee eeeeeeeeeeee      eeee
    eeeee                 eeeee
      eeeeeee         eeeeeee
         eeeeeeeeeeeeeeeee"#,
            colors: &[4, 7, 1],
        },
        small: Some(LogoArt {
            art: r#"${c2}  _______
 / ____  \\
/  |  /  /\\
|__\\ /  / |
\\   /__/  /
 \\_______/"#,
            colors: &[4, 7, 1],
        }),
    },
    Logo {
        name: "zorin",
        full: LogoArt {
            art: r#"${c1}        `osssssssssssssssssssso`
       .osssssssssssssssssssssso.
      .+oooooooooooooooooooooooo+.


  `::::::::::::::::::::::.         .:`
 `+ssssssssssssssssss+:.`     `.:+ssso`
.ossssssssssssssso/.       `-+ossssssso.
ssssssssssssso/-`      `-/osssssssssssss
.ossssssso/-`      .-/ossssssssssssssso.
 `+sss+:.      `.:+ssssssssssssssssss+`
  `:.         .::::::::::::::::::::::`


      .+oooooooooooooooooooooooo+.
       -osssssssssssssssssssssso-
        `osssssssssssssssssssso`"#,
            colors: &[4, 6],
        },
        small: None,
    },
    Logo {
        name: "pop",
        full: LogoArt {
            art: r#"${c1}             /////////////
         /////////////////////
      ///////${c2}*767${c1}////////////////
    //////${c2}7676767676*${c1}//////////////
   /////${c2}76767${c1}//${c2}7676767${c1}//////////////
  /////${c2}767676${c1}///${c2}*76767${c1}///////////////
 ///////${c2}767676${c1}///${c2}76767${c1}.///${c2}7676*${c1}///////
/////////${c2}767676${c1}//${c2}76767${c1}///${c2}767676${c1}////////
//////////${c2}76767676767${c1}////${c2}76767${c1}/////////
///////////${c2}76767676${c1}//////${c2}7676${c1}//////////
////////////,${c2}7676${c1},///////${c2}767${c1}///////////
/////////////*${c2}7676${c1}///////${c2}76${c1}////////////
///////////////${c2}7676${c1}////////////////////
 ///////////////${c2}7676${c1}///${c2}767${c1}////////////
  //////////////////////${c2}'${c1}////////////
   //////${c2}.7676767676767676767,${c1}//////
    /////${c2}767676767676767676767${c1}/////
      ///////////////////////////
         /////////////////////
             /////////////"#,
            colors: &[6, 7],
        },
        small: Some(LogoArt {
            art: r#"${c1}______
\\   _ \\        __
 \\ \\ \\ \\      / /
  \\ \\_\\ \\    / /
   \\  ___\\  /_/
    \\ \\    _
   __\\_\\__(_)_
  (___________)`"#,
            colors: &[6, 7],
        }),
    },
    Logo {
        name: "manjaro",
        full: LogoArt {
            art: r#"${c1}██████████████████  ████████
██████████████████  ████████
██████████████████  ████████
██████████████████  ████████
████████            ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████"#,
            colors: &[2, 7],
        },
        small: Some(LogoArt {
            art: r#"${c1}||||||||| ||||
||||||||| ||||
||||      ||||
|||| |||| ||||
|||| |||| ||||
|||| |||| ||||
|||| |||| ||||"#,
            colors: &[2, 7],
        }),
    },
    Logo {
        name: "endeavouros",
        full: LogoArt {
            art: r#"${c1}                     ./${c2}o${c3}.
${c1}                   ./${c2}sssso${c3}-
${c1}                 `:${c2}osssssss+${c3}-
${c1}               `:+${c2}sssssssssso${c3}/.
${c1}             `-/o${c2}ssssssssssssso${c3}/.
${c1}           `-/+${c2}sssssssssssssssso${c3}+:`
${c1}         `-:/+${c2}sssssssssssssssssso${c3}+/.
${c1}       `.://o${c2}sssssssssssssssssssso${c3}++-
${c1}      .://+${c2}ssssssssssssssssssssssso${c3}++:
${c1}    .:///o${c2}ssssssssssssssssssssssssso${c3}++:
${c1}  `:////${c2}ssssssssssssssssssssssssssso${c3}+++.
${c1}`-////+${c2}ssssssssssssssssssssssssssso${c3}++++-
${c1} `..-+${c2}oosssssssssssssssssssssssso${c3}+++++/`
   ./++++++++++++++++++++++++++++++/:.
  `:::::::::::::::::::::::::------``"#,
            colors: &[1, 5, 4],
        },
        small: None,
    },
    Logo {
        name: "mx",
        full: LogoArt {
            art: r#"${c3}MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMNMMMMMMMMM
MMMMMMMMMMNs..yMMMMMMMMMMMMMm: +NMMMMMMM
MMMMMMMMMN+    :mMMMMMMMMMNo` -dMMMMMMMM
MMMMMMMMMMMs.   `oNMMMMMMh- `sNMMMMMMMMM
MMMMMMMMMMMMN/    -hMMMN+  :dMMMMMMMMMMM
MMMMMMMMMMMMMMh-    +ms. .sMMMMMMMMMMMMM
MMMMMMMMMMMMMMMN+`   `  +NMMMMMMMMMMMMMM
MMMMMMMMMMMMMMNMMd:    .dMMMMMMMMMMMMMMM
MMMMMMMMMMMMm/-hMd-     `sNMMMMMMMMMMMMM
MMMMMMMMMMNo`   -` :h/    -dMMMMMMMMMMMM
MMMMMMMMMd:       /NMMh-   `+NMMMMMMMMMM
MMMMMMMNo`         :mMMN+`   `-hMMMMMMMM
MMMMMMh.            `oNMMd:    `/mMMMMMM
MMMMm/                -hMd-      `sNMMMM
MMNs`                   -          :dMMM
Mm:                                 `oMM
MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM"#,
            colors: &[4, 6, 7],
        },
        small: Some(LogoArt {
            art: r#"${c3}    \\\\  /
     \\\\/
      \\\\
   /\\/ \\\\
  /  \\  /\\
 /    \\/  \\
/__________\\"#,
            colors: &[4, 6, 7],
        }),
    },
    Logo {
        name: "macos",
        full: LogoArt {
            art: r#"${c1}                    'c.
                 ,xNMM.
               .OMMMMo
               OMMM0,
     .;loddo:' loolloddol;.
   cKMMMMMMMMMMNWMMMMMMMMMM0:
${c2} .KMMMMMMMMMMMMMMMMMMMMMMMWd.
 XMMMMMMMMMMMMMMMMMMMMMMMX.
${c3};MMMMMMMMMMMMMMMMMMMMMMMM:
:MMMMMMMMMMMMMMMMMMMMMMMM:
${c4}.MMMMMMMMMMMMMMMMMMMMMMMMX.
 kMMMMMMMMMMMMMMMMMMMMMMMMWd.
 ${c5}.XMMMMMMMMMMMMMMMMMMMMMMMMMMk
  .XMMMMMMMMMMMMMMMMMMMMMMMMK.
    ${c6}kMMMMMMMMMMMMMMMMMMMMMMd
     ;KMMMMMMMWXXWMMMMMMMk.
       .cooc,.    .,coo:."#,
            colors: &[2, 3, 1, 1, 5, 4],
        },
        small: Some(LogoArt {
            art: r#"${c1}       .:'
    _ :'_
${c2} .'`_`-'_``.
:________.-'
${c3}:_______:
:_______:
${c4} :_______`-;
${c5}  `._.-._.'"#,
            colors: &[2, 3, 1, 5, 4],
        }),
    },
    Logo {
        name: "linux",
        full: LogoArt {
            art: r#"${c2}        #####
${c2}       #######
${c2}       ##${c1}O${c2}#${c1}O${c2}##
${c2}       #${c3}#####${c2}#
${c2}     ##${c1}##${c3}###${c1}##${c2}##
${c2}    #${c1}##########${c2}##
${c2}   #${c1}############${c2}##
${c2}   #${c1}############${c2}###
${c3}  ##${c2}#${c1}###########${c2}##${c3}#
${c3}######${c2}#${c1}#######${c2}#${c3}######
${c3}#######${c2}#${c1}#####${c2}#${c3}#######
${c3}  #####${c2}#######${c3}#####"#,
            colors: &[4, 7, 1],
        },
        small: None,
    },
];

fn canonical(name: &str) -> String {
    let key = name.trim().to_lowercase().replace(' ', "-");
    let mapped = match key.as_str() {
        "linuxmint" | "mint" | "lm" | "linux-mint" => "linuxmint",
        "opensuse"
        | "opensuse-leap"
        | "opensuse-tumbleweed"
        | "suse"
        | "sles"
        | "sle"
        | "tumbleweed"
        | "leap" => "opensuse",
        "macos" | "mac" | "osx" | "darwin" | "mac-os" | "mac-os-x" => "macos",
        "pop" | "popos" | "pop_os" | "pop!_os" | "pop-os" | "pop_os!" => "pop",
        "elementary" | "elementaryos" | "elementary-os" => "elementary",
        "raspbian" | "raspios" | "raspberrypios" | "raspberry-pi-os" | "raspberrypi" => "raspbian",
        "endeavouros" | "endeavour-os" | "endeavour" => "endeavouros",
        "mx" | "mxlinux" | "mx-linux" => "mx",
        "archlinux" | "arch-linux" => "arch",
        "cachyos" | "cachy-os" => "cachyos",
        "tux" | "gnu-linux" | "generic" => "linux",
        "kali-linux" => "kali",
        "nix" | "nix-os" => "nixos",
        "voidlinux" | "void-linux" => "void",
        "alpinelinux" | "alpine-linux" => "alpine",
        "gentoolinux" | "gentoo-linux" => "gentoo",
        "fedoralinux" | "fedora-linux" | "rhel" | "centos" | "rocky" | "rockylinux"
        | "almalinux" | "alma" => "fedora",
        "kubuntu" | "xubuntu" | "lubuntu" | "ubuntu-mate" | "ubuntustudio" | "ubuntu-studio"
        | "ubuntu-budgie" | "ubuntu-cinnamon" => "ubuntu",
        "devuan" => "debian",
        "manjaro-linux" => "manjaro",
        "zorinos" | "zorin-os" => "zorin",
        other => other,
    };
    mapped.to_string()
}

/// Look up a logo by name or alias (case-insensitive).
pub fn find(name: &str) -> Option<&'static Logo> {
    let key = canonical(name);
    LOGOS.iter().find(|logo| logo.name == key.as_str())
}

/// Pick the best logo for a distribution ID, falling back to ID_LIKE entries.
pub fn for_distro(id: &str, id_like: &[String]) -> Option<&'static Logo> {
    if let Some(logo) = find(id) {
        return Some(logo);
    }
    id_like.iter().find_map(|like| find(like))
}

/// Generic Linux (Tux) logo used when no distribution-specific art matches.
pub fn fallback() -> &'static Logo {
    LOGOS
        .iter()
        .find(|logo| logo.name == "linux")
        .expect("built-in linux logo missing")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_cachyos_logo() {
        assert_eq!(find("CachyOS").expect("cachyos logo").name, "cachyos");
        assert_eq!(
            for_distro("cachyos", &["arch".to_string()])
                .expect("cachyos distro logo")
                .name,
            "cachyos"
        );
    }
}

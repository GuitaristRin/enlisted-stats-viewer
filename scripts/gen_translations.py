import json, re

weapons = sorted(set(line.strip() for line in open('C:/Users/mc158/Desktop/weapon_names.txt','r',encoding='utf-8') if line.strip()))
vehicles = sorted(set(line.strip() for line in open('C:/Users/mc158/Desktop/vehicle_names.txt','r',encoding='utf-8') if line.strip()))

# ── Weapon translations ──
EXACT_WEP = {
    'Artillery': '火炮', 'Explosion Pack': '炸药包', 'Tnt Block': 'TNT炸药',
    'Environmental': '环境击杀', 'Two Inch Mortar': '2英寸迫击炮',
    'F1': 'F1手榴弹', 'M24 Grenade': 'M24手榴弹', 'Uk Mills Grenade': '米尔斯手榴弹',
    'Panzerfaust 60': '铁拳60火箭筒', 'M1 Bazooka': 'M1巴祖卡火箭筒',
    'M1 Carbine': 'M1卡宾枪', 'M1 Garand': 'M1加兰德步枪',
    'M1A1 Thompson': 'M1A1汤普森冲锋枪',
    'Thompson M1928A1 Box Mag': '汤普森M1928A1盒式弹匣',
    'M1903 Springfield': 'M1903春田步枪', 'M1903A1 Springfield': 'M1903A1春田步枪',
    'M1903A1 Springfield Usmc': 'M1903A1春田步枪(陆战队)',
    'M1917 Enfield': 'M1917恩菲尔德步枪', 'M3 Submachine Gun': 'M3冲锋枪',
    'M3A1 Grease Gun': 'M3A1黄油枪', 'M50 Reising': 'M50莱辛冲锋枪',
    'M1911': 'M1911手枪', 'Colt New Service M1909': '柯尔特M1909新服务型',
    'Colt Monitor': '柯尔特监察者', 'Browning M1918A2': '勃朗宁M1918A2',
    'Browning HP': '勃朗宁大威力手枪',
    'Pre War Kar98K': '战前Kar98K步枪',
    'Pre War Kar98K With Scope Mount Gun': '战前Kar98K镜座枪',
    'Mauser 98K': '毛瑟98K步枪', 'Kar98K With Scope Mount Gun': 'Kar98K镜座枪',
    'Gewehr 33 40': 'Gewehr 33/40步枪', 'Gewehr 41': 'Gewehr 41半自动步枪',
    'Gewehr 43': 'Gewehr 43半自动步枪', 'Gewehr 43 Dfr': 'Gewehr 43半自动(DFR)',
    'Vg 2': 'VG 2人民步枪',
    'Stg 44': 'StG44突击步枪', 'Stg 44 Rail': 'StG44导轨型',
    'Mkb 42 H 15 Rounds': 'Mkb 42(H) 15发', 'Fg 42 Model 2': 'FG42 II型',
    'Mp40': 'MP40冲锋枪', 'Mp 38': 'MP38冲锋枪', 'Mp 28': 'MP28冲锋枪',
    'Mp 34 Jp': 'MP34冲锋枪(日)', 'Mp 35 Long Barrel': 'MP35长管冲锋枪',
    'Mp34O': 'MP34(o)冲锋枪', 'Mp 18': 'MP18冲锋枪',
    'Ppsh 41 Box': 'PPSh-41盒式弹匣', 'Pps 42': 'PPS-42冲锋枪',
    'Pps 43': 'PPS-43冲锋枪', 'Pps 43 Captured': '缴获PPS-43冲锋枪',
    'Ppd 34': 'PPD-34冲锋枪', 'Ppd 34 38': 'PPD-34/38冲锋枪',
    'Svt 38': 'SVT-38半自动步枪', 'Sniper Svt 38': 'SVT-38狙击型',
    'Svt 40': 'SVT-40半自动步枪',
    'Mosin M44': '莫辛-纳甘M44卡宾枪', 'Mosin M38': '莫辛-纳甘M38卡宾枪',
    'Mosin M91': '莫辛-纳甘M91步枪', 'Mosin M91 30': '莫辛-纳甘M91/30步枪',
    'Mosin M91 30 Vpgs': '莫辛-纳甘M91/30 VPGS',
    'Mosin Dragoon': '莫辛-纳甘龙骑兵步枪', 'Mosin M1907': '莫辛-纳甘M1907卡宾枪',
    'Dpm': 'DPM轻机枪', 'Dp 27': 'DP-27轻机枪', 'Dp 28': 'DP-28轻机枪',
    'Mg34': 'MG34通用机枪', 'Mg 34': 'MG34通用机枪', 'Mg 42 Beltfed': 'MG42弹链供弹',
    'Mg 13': 'MG13轻机枪', 'Mg 30': 'MG30轻机枪', 'Mg 15': 'MG15机枪',
    'Mg 17': 'MG17机枪', 'Mg 81': 'MG81机枪', 'Mg 131': 'MG131机枪',
    'Beretta M38': '贝雷塔M38冲锋枪', 'Beretta M1918': '贝雷塔M1918冲锋枪',
    'Bren Mk1': '布伦Mk1轻机枪', 'Bren Mk2': '布伦Mk2轻机枪',
    'Sten Mk2': '斯登Mk2冲锋枪', 'Sten Mk5': '斯登Mk5冲锋枪',
    'Lanchester 32': '兰切斯特32冲锋枪', 'Owen Mk1 42': '欧文Mk1/42冲锋枪',
    'Smle Mk3': 'SMLE Mk3李-恩菲尔德',
    'Lee Enfield No4 Mk1': '李-恩菲尔德No.4 Mk1',
    'Lee Enfield No4 Mk1 With Scope': '李-恩菲尔德No.4 Mk1狙击型',
    'Enfield P14': '恩菲尔德P14步枪', 'Ross Rifle': '罗斯步枪',
    'Vz 24': 'Vz.24步枪', 'Vz 27': 'Vz.27手枪', 'Zb 26': 'ZB26轻机枪',
    'Zk 383': 'ZK383冲锋枪',
    'Mannlicher M1895': '曼利夏M1895步枪',
    'Mannlicher M1895 Carbine': '曼利夏M1895卡宾枪',
    'Carcano M41 Default': '卡尔卡诺M41步枪',
    'Armaguera Mod 39': '阿玛格拉M39步枪',
    'Breda Mod 30': '布雷达M30轻机枪', 'Fnab 43': 'FNAB-43冲锋枪',
    'Arisaka Type 38': '三八式步枪', 'Arisaka Type 38 Carbine': '三八式卡宾枪',
    'Arisaka Type 99 Early Short': '九九式短步枪(早期)',
    'Arisaka Type 99 Long': '九九式长步枪', 'Arisaka Type 99 Late': '九九式步枪(后期)',
    'Arisaka Type 97': '九七式狙击步枪',
    'Type 100 Smg Early': '百式冲锋枪(早期)', 'Type 11 Lmg': '十一年式轻机枪',
    'Type 96 Lmg': '九六式轻机枪', 'Type 99 Lmg': '九九式轻机枪',
    'Type 2 Smg': '二式冲锋枪',
    'Type Hei Rifle': '丙型步枪', 'Type Hei Automatic Rifle': '丙型自动步枪',
    'Type 2 Ho I': '二式炮战车',
    'Nambu Type 97 Lmg': '南部九七式轻机枪',
    'Nambu Type 2A Smg': '南部二式冲锋枪', 'Nambu Type 14': '南部十四式手枪',
    'T20 Early Rifle': 'T20早期型步枪', 'Vstg 1 5': 'VStG 1-5突击步枪',
    'Tkb 336': 'TKB-336突击步枪', 'Fedorov Rifle 5 Rounds': '费德洛夫5发步枪',
    'Sichuan Smg': '四川冲锋枪', 'Berezin Smg': '别雷津冲锋枪',
    'Thompson Sichuan Smg': '四川汤普森冲锋枪',
    'P 38': 'P38手枪', 'P 38G1 Assault': 'P38G1突击型',
    'Luger': '鲁格手枪', 'Nagant M1895': '纳甘M1895左轮',
    'Webley Mk6': '韦伯利Mk6左轮', 'M1917 Revolver': 'M1917左轮',
    'S&W Model 10': '史密斯威森M10左轮', 'Colt 1917': '柯尔特1917左轮',
    'Tt 33': 'TT-33手枪', 'Tt 1933': 'TT-1933手枪', 'Ppk': 'PPK手枪',
    'M1918 Tankgewehr': 'M1918反坦克步枪',
    'Ptrs 41 Late': 'PTRS-41反坦克步枪(后期)',
    'Ptrd 41': 'PTRD-41反坦克步枪', 'Lahti L 39': '拉蒂L-39反坦克步枪',
    'Madsen': '麦德森轻机枪',
    'Mondragon M1908 10 Round': '蒙德拉贡M1908 10发',
    'Sig Ke 7 Ger': 'SIG KE7机枪',
    'Tz 45': 'TZ-45冲锋枪',
    'Kretz P13': '克雷茨P13冲锋枪',
    'Owen Mk1': '欧文Mk1冲锋枪',
    'Mannlicher M1895 Scope': '曼利夏M1895狙击型',
    'Beretta M38 Halloween 2025': '贝雷塔M38万圣节2025',
    'Breda PG': '布雷达PG步枪',
    'Fucile Armaguerra Mod 39': '阿玛格拉M39步枪',
}

def translate_weapon(name):
    if name in EXACT_WEP:
        return EXACT_WEP[name]
    n = name
    if 'Grenade' in n: n = n.replace('Grenade','手榴弹')
    if 'Mine' in n: n = n.replace('Mine','地雷')
    if 'Panzerfaust' in n: n = n.replace('Panzerfaust','铁拳')
    if 'Bazooka' in n: n = n.replace('Bazooka','巴祖卡')
    if 'Launcher' in n: n = n.replace('Launcher','发射器')
    if 'Mortar' in n: n = n.replace('Mortar','迫击炮')
    if 'Pistol' in n: n = n.replace('Pistol','手枪')
    if 'Revolver' in n: n = n.replace('Revolver','左轮')
    if 'Shotgun' in n: n = n.replace('Shotgun','霰弹枪')
    if 'Sniper Rifle' in n: n = n.replace('Sniper Rifle','狙击步枪')
    elif 'Sniper' in n and 'Rifle' not in n: n = n.replace('Sniper','狙击')
    if 'Rifle' in n: n = n.replace('Rifle','步枪')
    if 'Submachine' in n: n = n.replace('Submachine','冲锋枪')
    if 'Machine Gun' in n: n = n.replace('Machine Gun','机枪')
    if 'Lmg' in n: n = n.replace('Lmg','轻机枪')
    if 'Assault' in n and 'Rifle' not in n: n = n.replace('Assault','突击')
    return n

def translate_vehicle(name):
    n = name
    exact = {
        'Unknown': '未知',
        'Pzkpfw': '装甲车', 'Sdkfz': '装甲车', 'Flakpanzer': '防空装甲车',
        'Jagdpanzer': '驱逐战车', 'Sturmpanzer': '突击装甲车',
        'Sturmtiger': '突击虎式', 'Panzer': '装甲',
    }
    for k, v in exact.items():
        n = n.replace(k, v)
    n = n.replace('Ausf','型')
    # Country prefixes
    if n.startswith('Germ '): n = '德·' + n[5:]
    elif n.startswith('Us '): n = '美·' + n[3:]
    elif n.startswith('Ussr '): n = '苏·' + n[5:]
    elif n.startswith('Jp '): n = '日·' + n[3:]
    elif n.startswith('Uk '): n = '英·' + n[3:]
    elif n.startswith('It '): n = '意·' + n[3:]
    elif n.startswith('Fr '): n = '法·' + n[3:]
    elif n.startswith('Ch '): n = '中·' + n[3:]
    # Roman numerals and models
    n = n.replace('Iii','III').replace('Ii','II').replace('Iv','IV')
    n = n.replace('Vi','VI').replace('Vii','VII')
    # Campaign suffixes
    for c in [' Moscow',' Stalingrad',' Berlin',' Tunisia',' Tunis',
              ' Pacific',' Normandy',' Ardennes',' Rhze',' Bulge']:
        n = n.replace(c, f'({c.strip()})')
    # Common vehicle name translations
    n = n.replace('Tiger I','虎I').replace('Tiger Ii','虎II')
    n = n.replace('Tiger','虎式')
    n = n.replace('Panther','黑豹').replace('Leopard','豹式')
    n = n.replace('Sherman','谢尔曼').replace('Stuart','斯图亚特')
    n = n.replace('Churchill','丘吉尔').replace('Matilda','玛蒂尔达')
    n = n.replace('Crusader','十字军').replace('Valentine','瓦伦丁')
    n = n.replace('Halftrack','半履带').replace('Scout Car','侦察车')
    n = n.replace('Kv','KV-').replace('Is','IS-').replace('T 34','T-34')
    n = n.replace('T 28','T-28').replace('T 26','T-26').replace('T 60','T-60')
    n = n.replace('T 70','T-70').replace('Bt ','BT-')
    n = n.replace('Su ','SU-').replace('Zsu ','ZSU-')
    n = n.replace('Ba ','BA-')
    n = n.replace('L 11','L-11').replace('L 10','L-10')
    return n

# Generate
zh_cn = {}
for w in weapons: zh_cn[w] = translate_weapon(w)
for v in vehicles: zh_cn[v] = translate_vehicle(v)

with open('C:/Users/mc158/Desktop/weapon_zh_cn.json','w',encoding='utf-8') as f:
    json.dump(zh_cn, f, ensure_ascii=False, indent=2)
print(f'Total: {len(zh_cn)} translations')
print(f'File: /tmp/weapon_zh_cn.json')
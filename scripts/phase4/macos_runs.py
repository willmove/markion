"""Isolated macOS driver for the instrumented archive. Requires AX permission."""
import argparse
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import time

def now():
    return time.time_ns()//1000

def wait_for(fn, timeout=15):
    end = time.monotonic()+timeout
    while time.monotonic()<end:
        val=fn()
        if val:
            return val
        time.sleep(.008)
    raise RuntimeError("Timed out waiting for the application")

class Window:
    def __init__(self, binary, profile, paths, reuse=False):
        self.home=profile
        self.log=profile/"events.csv"
        config=profile/"config/markion"
        config.mkdir(parents=True)
        (config/"config.toml").write_text(f'''single_instance = {str(reuse).lower()}
check_for_updates_on_startup = false
last_update_check = "{time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime())}"
sidebar_visible = false
language = "en"
interface_zoom = 100
follow_system_appearance = false
theme = "Paper"
[auto_save]
enabled = false
''')
        self.env=dict(os.environ,HOME=str(profile),CFFIXED_USER_HOME=str(profile),
            XDG_CONFIG_HOME=str(profile/"config"), XDG_CACHE_HOME=str(profile/"cache"),
            XDG_DATA_HOME=str(profile/"data"), MARKION_PROFILE_VISUAL_INPUT="1",MARKION_SAMPLE_LOG=str(self.log))
        self.binary=binary
        self.born=now()
        self.proc=self.launch(paths)
        self.first=self.event('first_paint',self.born)
        self.key('front')
        if 'keylayout.ABC' not in self.key('input'):
            raise RuntimeError("Select ABC before the isolated native run")
    def launch(self,paths):
        with (self.home/"stderr.log").open("ab") as stream:
            return subprocess.Popen([self.binary,*paths],cwd=self.home,env=self.env,stderr=stream,stdout=stream)
    def key(self,*ops):
        if self.proc.poll() is not None:
            raise RuntimeError("Process exited")
        return subprocess.check_output([args.probe,str(self.proc.pid),*ops],text=True).strip()
    def rows(self):
        if not self.log.exists():
            return []
        return [(int(t),k,int(v)) for t,k,v in csv.reader(self.log.read_text().splitlines()) if v.isdecimal()]
    def event(self,kind,since):
        def read():
            return next((r for r in self.rows() if r[0]>=since and r[1]==kind),None)
        return wait_for(read)
    def close(self):
        self.key('front','cmd:12')
        self.proc.wait(timeout=12)


def startup():
    for folder in ["0","15000"]:
        profile=args.out/f"launch-{folder}"
        data=profile/"files"
        data.mkdir(parents=True)
        for path in (args.fixtures/folder).glob('*.md'):
            shutil.copyfile(path,data/path.name)
        source=data/"start.md"
        before=source.read_bytes()
        for i in range(args.samples):
            app=Window(args.binary,profile/f"run-{i}",[source])
            key=int(app.key('key:7'))
            accept=app.event('accept',key)[0]
            paint=app.event('input',key)[0]
            scan=app.event('scan',app.born)
            app.key("cmd:1","wait:140")
            observed=source.read_bytes()
            good=observed==b"x"+before
            if not good:
                raise RuntimeError(f"First edit mismatch {folder} {i}: {observed!r}")
            app.key("cmd:6","wait:70","cmd:1","wait:140")
            wait_for(lambda:source.read_bytes()==before)
            row=dict(mode="first-process" if i==0 else "warm-process",entries=int(folder),
                iteration=i,first_paint_ms=(app.first[0]-app.born)/1000,
                sent_ms=(key-app.born)/1000,accepted_ms=(accept-app.born)/1000,
                edited_ms=(paint-app.born)/1000,scan_ms=(scan[0]-app.born)/1000,scanned=scan[2],
                first_byte_verified=good,undo_verified=True)
            write("startup",row)
            app.close()
        # Do not route requests to an existing personal instance. Use a
        # dedicated process and the normal in-window Open Recent/Quick Open path.
        peers=[data/f"probe-{i}.md" for i in range(args.samples)]
        for peer in peers:
            peer.write_bytes(before)
        app=Window(args.binary,profile/"reuse",[source])
        app.event("scan",app.born)
        for i,peer in enumerate(peers):
            # Time from executing Open to painted target, excluding query entry.
            app.key("cmd:35","wait:170",*ascii_keys(peer.stem),"wait:100")
            start=int(app.key("key:36"))
            body=app.event("body",start)[0]
            sent=int(app.key("key:7"))
            accept=app.event("accept",sent)[0]
            paint=app.event("input",sent)[0]
            app.key("cmd:1","wait:160")
            wait_for(lambda:peer.read_bytes()==b"x"+before)
            app.key("cmd:6","wait:100","cmd:1","wait:180")
            wait_for(lambda:peer.read_bytes()==before)
            write("startup",dict(mode="in-window",entries=int(folder),iteration=i,first_paint_ms=(body-start)/1000,
                sent_ms=(sent-start)/1000,accepted_ms=(accept-start)/1000,edited_ms=(paint-start)/1000,
                first_byte_verified=True,undo_verified=True))
            app.key('cmd:13','wait:200')
        app.close()


def ascii_keys(text):
    keys="asdfhgzxcv_bqweryt123465=97-80]ou[ip_lj'k;\\,/nm."
    return ["key:"+str(keys.index(c)) for c in text]


def write(name,row):
    with (args.out/(name+".jsonl")).open("a") as out:
        print(json.dumps(row),file=out,flush=True)


def counters(app):
    ts,cpu,interrupts,wake,rss,footprint,energy,front=map(int,app.key("sample").split(','))
    frames=sum(1 for t,k,v in app.rows() if k=="render")
    return [ts,cpu,interrupts,wake,rss,footprint,energy,front,frames]


def idle():
    for n in args.tabs:
        tabs=sorted((args.fixtures/"tabs").glob("*.md"))[:n]
        processes={}
        for phase in ['background','foreground']:
            app=Window(args.binary,args.out/f"tabs-{n}-{phase}",tabs)
            processes[phase]=app
            wait_for(lambda:any(k=="render" and v==n for _,k,v in app.rows()))
            app.key('front' if phase=='foreground' else 'hide')
        time.sleep(12)
        previous={key:counters(app) for key,app in processes.items()}
        start=time.monotonic()
        for i in range(1,61):
            time.sleep(max(0,start+5*i-time.monotonic()))
            for phase,app in processes.items():
                prev=previous[phase]
                cur=counters(app)
                dt=(cur[0]-prev[0])/1e6
                write('idle',dict(tabs=n,phase=phase,interval=i,seconds=dt,
                    foreground=cur[7],begin_foreground=prev[7],cpu_pct=(cur[1]-prev[1])/1e7/dt,
                    interrupts=cur[2]-prev[2],idle_wakeups=cur[3]-prev[3],
                    rss_mib=cur[4]/2**20,footprint_mib=cur[5]/2**20,
                    energy_mj=(cur[6]-prev[6])/1e6 if cur[6] else None,
                    renders=cur[8]-prev[8]))
                previous[phase]=cur
        for app in reversed(list(processes.values())):
            app.close()


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument('task',choices=['startup','idle','typing','cycles'])
    for name in ('binary','probe','fixtures','out'):
        p.add_argument(name,type=lambda s:Path(s).resolve())
    p.add_argument('--samples',type=int,default=30)
    p.add_argument('--tabs',nargs='+',type=int,default=[1,10,30])
    args=p.parse_args()
    args.out.mkdir(parents=True,exist_ok=False)
    globals()[args.task]()

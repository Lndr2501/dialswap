"""Rechnet aus 7 Fotos der Einheit 124 542 xx 16 die Maße des Blechs (Buendelausgleich mit Kameramodell).
Einheit: Zifferblatt-Radius = 1. Den Maßstab setzt danach DIAL_MM. Ansicht von vorne, x rechts, y oben, z zum Fahrer.
Aufruf: python masse_aus_fotos.py  -> masse_foto.json"""
import json, numpy as np
from scipy.optimize import least_squares
DIAL_MM = 90.0   # aus eigenem Auto-Foto: Uhr-Striche gegen Oeffnung 84 mm, dazu Schraubenkoepfe M3 als Gegenprobe
# Bild: (x-Versatz, y-Versatz, Lupe), Punkte in Lupen-Pixeln
F = {
 'd2': ((180,100,2.5),dict(L1=(227,1110),L2=(430,1113),L3=(635,1117),L4=(843,1122),L5=(1056,1127),L6=(1270,1127),H1=(235,445),H2=(106,990),H3=(1164,1022),H4=(1205,297),H5=(831,104),h6=(1274,920),R1=(743,114),R2=(305,754),D=(291,642),E=(1384,1236),
   U01=(765,45),U02=(722,65),U03=(540,162),U04=(455,168),U05=(376,237),U06=(135,455),U07=(75,640),U08=(37,860),U09=(45,1080),U10=(75,1200),U11=(1370,920),U12=(1262,690),U13=(1238,500),U14=(1272,290),U15=(1240,275),U16=(930,200),U17=(866,145),U18=(858,38),N1=(705,1224),N2=(752,1226))),
 'f1': ((130,0,2.1),dict(L1=(372,1149),L2=(584,1096),L3=(787,1041),L4=(989,990),L5=(1197,941),L6=(1406,889),H1=(202,499),H2=(211,1066),H3=(1276,818),H4=(1135,124),H5=(718,22),h6=(1357,693),R1=(633,52),R2=(363,782),D=(318,682),
   U04=(350,168),U05=(290,262),U06=(100,520),U08=(98,925),U11=(1455,680),U12=(1290,460),U13=(1215,325),U14=(1205,115),U15=(1190,99),U16=(850,92),U17=(772,55),N1=(880,1120),N2=(930,1108))),
 'c1': ((0,0,2.0),dict(L1=(447,1051),L2=(666,1053),L3=(884,1055),L4=(1099,1054),L5=(1309,1052),L6=(1524,1053),H1=(469,401),H2=(314,932),H3=(1411,952),H4=(1414,286),H5=(1060,108),h6=(1512,853),R1=(978,115),R2=(540,695),D=(527,584),E=(1636,1158),
   U01=(998,60),U02=(958,66),U03=(775,150),U04=(695,150),U05=(614,208),U06=(365,420),U07=(290,620),U08=(243,800),U09=(240,1070),U10=(290,1155),U11=(1608,860),U12=(1490,665),U13=(1450,470),U14=(1480,285),U15=(1455,272),U16=(1165,200),U17=(1090,140),U18=(1085,55))),
 'd0': ((180,80,2.5),dict(l6=(130,1280),l5=(345,1278),l4=(573,1278),l3=(797,1270),l2=(1022,1270),l1=(1251,1265),H1=(1225,552),H2=(1361,1126),H3=(264,1161),A=(157,632),C=(1214,609),B=(690,1183),q9=(438,882),q3=(938,872),q6=(690,1140),S=(1223,848),T=(673,78))),
 'c0': ((260,0,2.2),dict(l5=(250,1356),l4=(503,1355),l3=(760,1363),l2=(1019,1365),l1=(1275,1367),H2=(1363,1207),H3=(157,1208),A=(46,638),C=(1298,660),B=(670,1294),q9=(380,939),q3=(965,948),q6=(672,1243),S=(1301,932),T=(673,22))),
 'f0': ((0,0,1.0),dict(l1=(712,612),l2=(602,606),l6=(198,596),H1=(737,252),H2=(774,535),A=(143,353),C=(711,355),B=(427,610),q9=(302,476),q3=(546,481),q6=(427,591),S=(702,480),T=(398,20))),
 'd1': ((0,0,1.0),dict(l6=(254,421),l5=(348,419),l4=(442,416),l3=(536,414),l2=(630,411),l1=(722,408),H2=(760,395),H3=(315,412),B=(497,322),q9=(401,246),q3=(582,243),q6=(495,312),S=(684,235),T=(482,83))),
 'c2': ((0,0,1.0),dict(l6=(61,490),l5=(281,483),l4=(492,480),l3=(695,476),l2=(882,474),H3=(208,541),S=(832,284))),
}
# gleiche Kamera, gleiche Brennweite
KAMERA = dict(d2='d0',d0='d0',d1='d0',c1='c0',c0='c0',c2='c0',f1='f0',f0='f0')
RUECK = {'d2','f1','c1'}
plate = sorted({k for _,(o,p) in F.items() for k in p if k[0] in 'LHhRDEUN' })
dial = ['q9','q3','q6','S','T']
names = list(F)
def rod(r):
    t=np.linalg.norm(r)+1e-12;k=r/t;K=np.array([[0,-k[2],k[1]],[k[2],0,-k[0]],[-k[1],k[0],0]])
    return np.eye(3)+np.sin(t)*K+(1-np.cos(t))*K@K
def unpack(v):
    n=len(plate);P=v[:2*n].reshape(-1,2);d=v[2*n:2*n+10].reshape(-1,2);H,hs=v[2*n+10:2*n+12];C=v[2*n+12:].reshape(-1,7)
    X={k:np.array([*P[i],0]) for i,k in enumerate(plate)}
    for i,k in enumerate(dial): X[k]=np.array([*d[i],H])
    X['A']=np.array([-1,0,H]);X['C']=np.array([1,0,H]);X['B']=np.array([0,-1,H])
    for i in range(1,7): X[f'l{i}']=X[f'L{i}']+[0,0,hs]
    return X,H,hs,C
def res(v,roh=False):
    X,H,hs,C=unpack(v);r=[];tags=[]
    for n,c in zip(names,C):
        (ox,oy,s),pts=F[n];R=rod(c[:3])
        for k,(u,w) in pts.items():
            q=R@X[k]+c[3:6];f=800*np.exp(c[6])
            e=np.array([f*q[0]/q[2]+480-(u/s+ox), f*q[1]/q[2]+360-(w/s+oy)])
            sig=5.0 if k[0]=='U' else 1.0
            r+=list(e/sig);tags.append((n,k,np.hypot(*e)))
        r.append((c[6]-C[names.index(KAMERA[n]),6])/0.03 if KAMERA[n]!=n else c[6]/0.2)
    if roh: return tags
    # Lampen in einer Reihe, gleicher Abstand (im Blech gestanzt): weiche Annahme
    L=np.array([X[f'L{i}'][:2] for i in range(1,7)])
    r+=list((np.diff(L,axis=0)-np.diff(L,axis=0).mean(0)).ravel()/0.01)
    # Stuetzen des Zifferblatts stehen auf den Nieten R1 und R2
    r+=list((X['T'][:2]-X['R1'][:2])/0.01)+list((X['S'][:2]-X['R2'][:2])/0.01)
    return np.array(r)
def start():
    P0=np.zeros((len(plate),2));(ox,oy,s),pts=F['d2']
    for i,k in enumerate(plate): u,w=pts[k];P0[i]=[-(u-700)/520,-(w-600)/520]
    d0=[[-.47,-.47],[.47,-.47],[0,-.92],[1,-.43],[0,1.02]]
    cam=[]
    for n in names:
        if n in RUECK: r=[0,0,np.pi] ;R=np.diag([-1.,-1,1.])   # Rueckseite: x gespiegelt durch Blick von hinten, Bild y nach unten
        else: r=[np.pi,0,0]
        if n=='d1': r=[np.pi-.8,0,0]
        if n=='c2': r=[np.pi-1.35,0,0]
        if n=='f1': r=[0,0,np.pi-.25]
        cam.append([*r,0,0,4.5,0])
    return np.concatenate([P0.ravel(),np.array(d0).ravel(),[.6,.25],np.array(cam,float).ravel()])
if __name__=='__main__':
    v=start()
    # c2 (Seitenblick) erst spaeter einpassen, sonst laeuft es weg
    alle=dict(F);c2=F.pop('c2');names.remove('c2')
    v=v[:-7]
    for loss,sc in (('soft_l1',20),('soft_l1',4)):
        v=least_squares(res,v,loss=loss,f_scale=sc,x_scale='jac',max_nfev=150).x
    F['c2']=c2;names.append('c2');X,H,hs,C=unpack(np.concatenate([v,np.zeros(7)]));f=C[names.index('c0')][6];best=None
    def rc(c):
        r=[]
        for k,(u,w) in c2[1].items():
            q=rod(c[:3])@X[k]+c[3:6];g=800*np.exp(f);z=max(q[2],.2);r+=[g*q[0]/z+480-u,g*q[1]/z+360-w]
        return np.array(r)
    for a in (.7,1.,1.2,1.35,1.5):
        for z in (2.5,4):
            t=least_squares(rc,[np.pi-a,0,0,0,0,z],loss='soft_l1',f_scale=10,max_nfev=200)
            if best is None or t.cost<best.cost: best=t
    print('c2 Start Fehler',np.abs(best.fun).max())
    v=np.concatenate([v,best.x,[f]])
    for loss,sc in (('soft_l1',4),('soft_l1',1.5)):
        s=least_squares(res,v,loss=loss,f_scale=sc,x_scale='jac',max_nfev=150);v=s.x
    X,H,hs,C=unpack(v);m=DIAL_MM/2
    t=res(v,True)
    for n in names:
        e=[x[2] for x in t if x[0]==n];i=names.index(n)
        print(n,'Fehler px Mittel %.2f max %.2f'%(np.mean(e),max(e)),max((x for x in t if x[0]==n),key=lambda x:x[2])[1],'f=%.0f Abstand=%.0f mm'%(800*np.exp(C[i][6]),C[i][5]*m))
    print('Zifferblatt ueber Blech %.1f mm, Huelsen %.1f mm hoch'%(H*m,hs*m))
    J=s.jac;cov=np.linalg.pinv(J.T@J)*max(1,2*s.cost/(len(s.fun)-len(v)));sd=np.sqrt(np.diag(cov))*m
    aus={}
    for i,k in enumerate(plate): aus[k]=[round(float(X[k][0]*m),2),round(float(X[k][1]*m),2)];print(k,aus[k],'+-%.2f'%max(sd[2*i],sd[2*i+1]))
    for k in dial: aus[k]=[round(float(a*m),2) for a in X[k][:2]];print(k,aus[k])
    print('Lampenabstand',np.linalg.norm(X['L1']-X['L6'])*m/5)
    print('sd H %.2f'%sd[2*len(plate)+10])
    json.dump({n:list(map(float,c)) for n,c in zip(names,C)},open('kameras.json','w'))
    json.dump(dict(dial_mm=DIAL_MM,H=round(float(H*m),2),huelse=round(float(hs*m),2),punkte=aus),open('masse_foto.json','w'),indent=1)

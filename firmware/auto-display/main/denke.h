// Der Bordcomputer ohne Hardware: Messwerte hinein, Seite und Zahlen heraus.
#pragma once
#include <stdbool.h>
#include <stdint.h>

// Übersicht, Sport, Reise und Reifen kommen von selbst, S_HANDY bei Zündung an
// und Motor aus. Der Rest nur vom Handy.
enum { S_INFO, S_SPORT, S_REISE, S_REIFEN, S_TEMP, S_HEFT, S_KOMPASS, S_HANDY, S_ZAHL, S_AUTO = S_ZAHL };
extern const char *const SEITE[S_ZAHL + 1];
enum { INNEN, AUSSEN, OEL };
// Was die Sportseite groß zeigt
enum { SP_SPITZE, SP_100, SP_100_FERTIG, SP_80, SP_80_FERTIG, SP_BREMST, SP_STEHT };

// Was die Fühler melden. Fehlt etwas, ist das zugehörige `..._ok` falsch.
typedef struct {
  bool kabel_ok, lage_ok, gps_ok;
  float rpm, volt;
  uint32_t gps_nr;         // zählt mit jeder GPS-Meldung hoch
  float gps_v, kurs, hoehe;  // km/h, Grad, m
  int sats;
  double lat, lon;
  int64_t utc;             // 0: noch keine Uhrzeit
  float temp[3];
  bool temp_ok[3];
  float druck[4], rtemp[4];
  bool reifen_ok[4];
  int handy;               // 0 keins, 1 im WLAN, 2 Seite offen
  float ax, ay;            // g: + beschleunigen, + Rechtskurve; mit Hangabtrieb
} Ein;

typedef struct {
  char name[28], termin[16];  // Termin als Text oder leer, dann zählen die Kilometer
  double km;
} Termin;

typedef struct { char name[32]; float la, lo; } Ort;
#define ORTE 16
// Zeiten in UTC-Sekunden, `sek` ist die Zeit in Bewegung
typedef struct { uint32_t nr, start, ende, sek; float km, la1, lo1, la2, lo2; } Fahrt;

// Wie die Fahrseiten aussehen
enum { BL_KLASSIK, BL_ZEIGER, BL_BALKEN, BL_RUHE, BL_ZAHL };
extern const char *const BLATT[BL_ZAHL];

// Bleibt gespeichert.
typedef struct {
  uint8_t tag, nacht, seite, hell, blatt;
  uint8_t buch;            // Fahrtenbuch führen
  uint8_t autos;           // Bit je Seite: darf von selbst kommen
  uint16_t blitz, tempo;
  float ue[5], achse, umfang;  // Getriebe, Hinterachse, Reifenumfang in m
  float tank_l, liter_100;
  Termin heft[3];
  Ort ort[ORTE];
  char wlan[17];           // Passwort, würfelt sich beim ersten Start selbst
} Einst;
typedef struct {
  double km, zeit;         // seit dem Tanken: km, Sekunden Fahrt
  float unten[3];          // Schwerkraft im Stand, aus Sicht des Sensors
  bool geeicht;
  Fahrt fahrt;             // läuft gerade, start 0: keine
  bool handy;              // war schon einmal verbunden
  float la, lo;            // letzter bekannter Ort, 0: noch keiner
} Merk;

typedef struct {
  char id[8];
  bool rot;
  char was[32], wert[16], hilfe[32];
} Warnung;

typedef struct {
  float v, steig, laengs, quer;  // km/h, sin, g, g
  bool v_ok;
  // Ohne Empfang gefahren, etwa im Tunnel: Luftlinie in km und wo sie begann. Gilt einen Takt.
  float nachtrag, von_la, von_lo;
  int gang;                // 0: keiner erkannt
  bool hochschalten;
  // 0–100: 0 aus, 1 läuft, 2 bereit, 3 geschafft
  int mess;
  float t100, t80_120, brems_m, brems_von;  // laufen mit
  int sport;               // SP_...
  float spitze;            // größte Kraft, seit die Sportseite da ist
  float spur[60][2];
  int spur_n;
  Warnung warn;            // läuft gerade als Vollbild
  float warn_t;
  int offen;               // 0 nichts, 1 Hinweis, 2 rot
  char offen_was[32];
  float grad[3];           // ganze Grad, zappeln nicht
  int seite;
  bool nacht;
  int stunde, minute, tag, monat, wtag;
  bool uhr_ok;
  int sonne_auf, sonne_unter;  // Minuten nach Mitternacht, -1 unbekannt
} Aus;

extern Einst einst;
extern Merk merk;

void denke_start(void);
void denke(const Ein *e, Aus *a, float dt);
// Drehzahl zu Tempo und Gang nach den eingestellten Übersetzungen
float denke_drehzahl(float v, int gang);

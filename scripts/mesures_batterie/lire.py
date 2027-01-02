"""Lecture d'un fichier MIDI : son tempo et ses notes (départ, durée, hauteur, force), en doubles croches."""
import mido

def load(p):
    m=mido.MidiFile(p,clip=True)
    tempo=None;notes=[]
    for t in m.tracks:
        a=0;on={}
        for e in t:
            a+=e.time
            if e.type=='set_tempo' and tempo is None: tempo=round(mido.tempo2bpm(e.tempo),1)
            if e.type=='note_on' and e.velocity: on.setdefault(e.note,[]).append((a,e.velocity))
            elif e.type in('note_off','note_on') and on.get(e.note):
                s,v=on[e.note].pop(0); notes.append((s*4/m.ticks_per_beat,(a-s)*4/m.ticks_per_beat,e.note,v))
    return tempo,sorted(notes)

import React from 'react';
import {createRoot} from 'react-dom/client';
import {Excalidraw,serializeAsJSON,exportToBlob} from '@excalidraw/excalidraw';
const locales = {es:'es-ES',en:'en',fr:'fr-FR',de:'de-DE',it:'it-IT',pt:'pt-PT',nl:'nl-NL',pl:'pl-PL',sv:'sv-SE',cs:'cs-CZ',ro:'ro-RO',el:'el-GR',uk:'uk-UA',ru:'ru-RU'};
let api;
const initialData=source?JSON.parse(source):{scrollToContent:true};
initialData.scrollToContent=true;
createRoot(document.querySelector('#board')).render(<Excalidraw initialData={initialData} langCode={locales[document.documentElement.lang] || 'es-ES'} excalidrawAPI={a=>{api=a;ready()}} UIOptions={{canvasActions:{loadScene:false,saveAsImage:false,export:false,saveToActiveFile:false}}}/>);
window.drawSave=async()=>{
 const elements=api.getSceneElements(),files=api.getFiles(),appState=api.getAppState();
 if(!elements.length)throw Error(labels[7]);
 const pic=await exportToBlob({elements,files,appState:{...appState,exportBackground:true,exportWithDarkMode:false},maxWidthOrHeight:1280,mimeType:'image/png'});
 const reader=new FileReader();
 reader.onload=()=>send({source:serializeAsJSON(elements,appState,files,'local'),png:reader.result.split(',')[1]});
 reader.readAsDataURL(pic);
}

// Only called by the dedicated renderer thread. No GTK context is changed.
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES3/gl3.h>
#include <stdio.h>
#include <string.h>

static GLuint program, texture;
static GLint params;
static GLuint shader(GLenum type, const char *source) {
    GLuint id = glCreateShader(type);
    glShaderSource(id, 1, &source, NULL);
    glCompileShader(id);
    GLint ok = 0;
    glGetShaderiv(id, GL_COMPILE_STATUS, &ok);
    if (!ok) {
        char log[2048] = {0};
        glGetShaderInfoLog(id, sizeof log, NULL, log);
        fprintf(stderr, "Helion GLSL: %s\n", log);
        glDeleteShader(id);
        return 0;
    }
    return id;
}
int material_init(const char *fragment, int verbose) {
    EGLDisplay display = eglGetPlatformDisplay(EGL_PLATFORM_SURFACELESS_MESA, EGL_DEFAULT_DISPLAY, NULL);
    if (!display || !eglInitialize(display,NULL,NULL) || !eglBindAPI(EGL_OPENGL_ES_API)) return 0;
    EGLConfig config;
    EGLint count;
    const EGLint attrs[] = { EGL_RENDERABLE_TYPE,EGL_OPENGL_ES3_BIT,EGL_SURFACE_TYPE,EGL_PBUFFER_BIT,EGL_NONE };
    if (!eglChooseConfig(display,attrs,&config,1,&count) || !count) return 0;
    const EGLint version[] = {EGL_CONTEXT_CLIENT_VERSION,3,EGL_NONE};
    EGLContext ctx = eglCreateContext(display,config,EGL_NO_CONTEXT,version);
    if (!ctx || !eglMakeCurrent(display,EGL_NO_SURFACE,EGL_NO_SURFACE,ctx)) return 0;
    const char *gpu = (const char *)glGetString(GL_RENDERER);
    if (!gpu) return 0;
    if (verbose) fprintf(stderr,"Helion GLES: %s\n",gpu);
    if (strstr(gpu,"llvmpipe") || strstr(gpu,"softpipe") || strstr(gpu,"Software Rasterizer")) return 0;
    GLuint vertex = shader(GL_VERTEX_SHADER,
       "#version 300 es\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0.,1.);}");
    GLuint frag = shader(GL_FRAGMENT_SHADER,fragment);
    if (!vertex || !frag) return 0;
    program=glCreateProgram();
    glAttachShader(program,vertex);
    glAttachShader(program,frag);
    glLinkProgram(program);
    glDeleteShader(vertex);
    glDeleteShader(frag);
    GLint ok=0;
    glGetProgramiv(program,GL_LINK_STATUS,&ok);
    if (!ok) return 0;
    glUseProgram(program);
    params=glGetUniformLocation(program,"u[0]");
    GLuint target;
    glGenFramebuffers(1,&target);
    glBindFramebuffer(GL_FRAMEBUFFER,target);
    glGenTextures(1,&texture);
    glBindTexture(GL_TEXTURE_2D,texture);
    glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_NEAREST);
    glDisable(GL_DITHER);
    return params>=0 && glGetError()==GL_NO_ERROR;
}
int material_render(int width,int height,const float *data,unsigned char *pixels) {
    static int w,h;
    if(w!=width || h!=height) {
        glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA8,width,height,0,GL_RGBA,GL_UNSIGNED_BYTE,NULL);
        glFramebufferTexture2D(GL_FRAMEBUFFER,GL_COLOR_ATTACHMENT0,GL_TEXTURE_2D,texture,0);
        if(glGetError()!=GL_NO_ERROR || glCheckFramebufferStatus(GL_FRAMEBUFFER)!=GL_FRAMEBUFFER_COMPLETE) return 0;
        w=width; h=height;
    }
    glViewport(0,0,w,h);
    glUniform4fv(params,5,data);
    glDrawArrays(GL_TRIANGLES,0,3);
    glReadPixels(0,0,w,h,GL_RGBA,GL_UNSIGNED_BYTE,pixels);
    return glGetError()==GL_NO_ERROR;
}

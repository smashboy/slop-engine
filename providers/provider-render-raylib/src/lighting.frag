#version 330
in vec3 worldPosition;
in vec3 worldNormal;
in vec2 texCoord;
uniform sampler2D texture0;
uniform vec4 colDiffuse;
uniform float alphaCutoff;
uniform float alphaBlend;
uniform vec3 ambientColor;
uniform vec3 lightDirection;
uniform vec3 lightColor;
uniform float lightIntensity;
uniform vec3 cameraPosition;
uniform vec3 fogColor;
uniform vec2 fogRange;
uniform float fogEnabled;
out vec4 finalColor;
void main() {
    vec4 base = texture(texture0, texCoord) * colDiffuse;
    if (base.a < alphaCutoff) discard;
    float diffuse = max(dot(normalize(worldNormal), -lightDirection), 0.0);
    vec3 lit = base.rgb * (ambientColor + lightColor * lightIntensity * diffuse);
    float fog = smoothstep(fogRange.x, fogRange.y, distance(cameraPosition, worldPosition)) * fogEnabled;
    finalColor = vec4(mix(lit, fogColor, fog), mix(1.0, base.a, alphaBlend));
}

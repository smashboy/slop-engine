#version 330
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
layout(location = 8) in mat4 instanceTransform;
uniform mat4 mvp;
out vec3 worldPosition;
out vec3 worldNormal;
out vec2 texCoord;
void main() {
    vec4 position = instanceTransform * vec4(vertexPosition, 1.0);
    worldPosition = position.xyz;
    worldNormal = normalize(transpose(inverse(mat3(instanceTransform))) * vertexNormal);
    texCoord = vertexTexCoord;
    gl_Position = mvp * position;
}
